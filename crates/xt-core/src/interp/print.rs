//! `print` and the commands around it (PRN-1 to PRN-6). `printing.rs` says
//! where each card goes; the host prints.

use super::*;
use crate::ast::Printing;
use crate::compile::Printed;
use crate::printing::{Job, Setup};

impl Interpreter {
    /// A print setting (PRN-3) as it is now.
    fn print_setting(&self, name: &str) -> String {
        self.hints
            .get(&name.to_lowercase())
            .cloned()
            .unwrap_or_else(|| paint_setting(name).map_or("", |s| s.1).to_string())
    }

    fn print_setup(&self) -> Setup {
        // Checked as they were set, so there are always enough.
        fn numbers<const N: usize>(text: &str) -> [f64; N] {
            let mut all = text.split(',').filter_map(|n| parse_num(n.trim()));
            std::array::from_fn(|_| all.next().unwrap_or(0.0))
        }
        let mut paper = numbers(&self.print_setting("printPaperSize"));
        if self
            .print_setting("printPaperOrientation")
            .ends_with("landscape")
        {
            paper.reverse();
        }
        Setup {
            paper,
            margins: numbers(&self.print_setting("printMargins")),
            gutters: numbers(&self.print_setting("printGutters")),
            scale: parse_num(&self.print_setting("printScale")).unwrap_or(1.0),
            rows_first: self.print_setting("printRowsFirst") != "false",
        }
    }

    /// `open printing`, `close printing`, and the rest (PRN-2). What to wait for
    /// while the host prints.
    pub(super) fn printing(
        &mut self,
        verb: Printing,
        host: &mut dyn Host,
    ) -> Result<Option<Waiting>, XtError> {
        self.result = Value::default();
        match verb {
            // One left open by a script that stopped with an error is
            // forgotten.
            Printing::Open => self.print_job = Some(Job::new()),
            Printing::Break => {
                if let Some(job) = &mut self.print_job {
                    job.page_break();
                }
            }
            Printing::Cancel => {
                if let Some(job) = &mut self.print_job {
                    job.cancelled = true;
                }
            }
            Printing::Reset => self
                .hints
                .retain(|name, _| !(name.starts_with("print") && paint_setting(name).is_some())),
            Printing::Close => {
                if let Some(job) = self.print_job.take() {
                    return self.send_job(job, host);
                }
            }
        }
        Ok(None)
    }

    /// `print` (PRN-1): the cards go into the job `open printing` started,
    /// or are printed at once. What to wait for
    /// while the host prints.
    pub(super) fn print_cards(
        &mut self,
        what: Printed,
        host: &mut dyn Host,
    ) -> Result<Option<Waiting>, XtError> {
        self.result = Value::default();
        let what = match what {
            Printed::Cards(marked) => {
                let stack = self.container_for(ObjKind::Card, None)?;
                let mut cards = self.numbered(stack, ObjKind::Card, None);
                if marked {
                    cards.retain(|&c| self.world.get_prop(c, "marked").is_ok_and(|m| m == "true"));
                }
                cards
            }
            Printed::Count => {
                let count = to_number(self.pop()?.trim())?;
                let here = self.current_card_or_err()?;
                let stack = self.container_for(ObjKind::Card, None)?;
                let cards = self.numbered(stack, ObjKind::Card, None);
                let after = cards.into_iter().skip_while(|&c| c != here);
                after.take(count.max(0.0) as usize).collect()
            }
            Printed::Object => {
                let reference = self.pop()?;
                let id = self.world.lookup_ref(&reference)?;
                match self.world.get(id).map(|o| o.kind) {
                    Some(ObjKind::Card) => vec![id],
                    Some(ObjKind::Stack) => self.numbered(id, ObjKind::Card, None),
                    _ => {
                        return Err(XtError::new(
                            "libreXTalk prints cards and stacks, not a control by itself yet",
                        ))
                    }
                }
            }
        };
        let into = self.pop()?;
        let end = self.pop()?;
        let start = self.pop()?;
        let region = if start.is_empty() && end.is_empty() {
            String::new()
        } else {
            format!("{start},{end}")
        };
        let into = if into.trim().is_empty() {
            None
        } else {
            let sides: Vec<f64> = into
                .split(',')
                .filter_map(|n| parse_num(n.trim()))
                .collect();
            match sides[..] {
                [l, t, r, b] if r > l && b > t => Some([l, t, r, b]),
                _ => {
                    return Err(XtError::new(format!(
                        "print: \"{into}\" is not left,top,right,bottom on the page"
                    )))
                }
            }
        };
        let batch = self.print_job.is_some();
        let mut job = self.print_job.take().unwrap_or_else(Job::new);
        // No card to print, as with no marked ones: nothing to print either.
        if job.cancelled || (what.is_empty() && !batch) {
            self.print_job = batch.then_some(job);
            return Ok(None);
        }
        let setup = self.print_setup();
        // PRN-5: paper is light, whatever the system is; a stack that is
        // dark by its own choice stays so.
        let mut look = look_of(host);
        look.system_dark = false;
        for card in what {
            // Drawn as it is now, whatever the script changes after this.
            let request = self
                .snapshot_request(card, &region, "", true, &look)
                .map_err(|e| XtError::new(e.message.replace("snapshot:", "print:")));
            let request = match request {
                Ok(request) => request,
                Err(e) => {
                    self.print_job = batch.then_some(job);
                    return Err(e);
                }
            };
            let size = request
                .as_array()
                .and_then(|a| a.get("size"))
                .map(|v| v.text().to_string())
                .unwrap_or_default();
            let mut sides = size.split(',').filter_map(parse_num);
            let size = [sides.next().unwrap_or(0.0), sides.next().unwrap_or(0.0)];
            match into {
                Some(rect) => job.place_into(rect, request, &setup),
                None => job.place(size, request, &setup),
            }
        }
        if batch {
            self.print_job = Some(job);
            return Ok(None);
        }
        self.send_job(job, host)
    }

    /// Give the job to the host (PRN-4).
    fn send_job(&mut self, mut job: Job, host: &mut dyn Host) -> Result<Option<Waiting>, XtError> {
        if job.cancelled {
            self.result = Value::from("Cancel");
            return Ok(None);
        }
        let [width, height] = self.print_setup().paper;
        let mut request = Array::new();
        request.set("paper", Value::from(format!("{width},{height}")));
        request.set("title", Value::from(self.print_setting("printTitle")));
        request.set(
            "borders",
            Value::from(self.print_setting("printCardBorders")),
        );
        let pdf = job.pdf.take().map(|(url, about)| {
            request.set("pdf", Value::from("true"));
            request.set("about", about);
            url
        });
        request.set("pages", job.pages());
        match host.print(&Value::from(request)) {
            Pending::Ready(done) => self.printed(done, pdf, host),
            Pending::Later => Ok(Some(Waiting::Print { pdf })),
        }
    }

    /// The host has printed: what it says is the result; or it made the
    /// PDF, which goes into its file as `put ... into url` would (PRN-6).
    pub(super) fn printed(
        &mut self,
        done: Result<Vec<u8>, XtError>,
        pdf: Option<String>,
        host: &mut dyn Host,
    ) -> Result<Option<Waiting>, XtError> {
        let bytes = done?;
        let Some(url) = pdf else {
            self.result = Value::from(String::from_utf8_lossy(&bytes).into_owned());
            return Ok(None);
        };
        match host.write_url(&url, &bytes, false) {
            Pending::Ready(done) => self.url_written(done, true, host)?,
            Pending::Later => return Ok(Some(Waiting::WriteUrl { file: true })),
        }
        Ok(None)
    }

    /// `open printing to pdf <file> [with options <array>]` (PRN-6). The
    /// permission to write is asked for here, before anything is drawn.
    pub(super) fn open_pdf(&mut self, host: &mut dyn Host) -> Result<(), XtError> {
        self.result = Value::default();
        let about = self.pop_value()?;
        let file = self.pop()?;
        if file.trim().is_empty() {
            return Err(XtError::new("open printing to pdf: the file has no name"));
        }
        let path = self.resolve_path(&file, host);
        self.require_url("binfile", &path, host)?;
        let mut job = Job::new();
        job.pdf = Some((format!("binfile:{path}"), about));
        self.print_job = Some(job);
        Ok(())
    }
}
