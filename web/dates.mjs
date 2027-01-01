// How the person's system writes dates and times (DAT-9), described once so
// that the engine, which can't ask the browser, writes them itself.

// A moment whose parts are all different, and all below 10 but the hour, so
// each part's form shows: Tuesday, March 2, 2027, 19:04:05.
const SAMPLE_DATE = Date.UTC(2027, 2, 2, 19, 4, 5);

const SYSTEM_FORMS = {
  "date.short": { dateStyle: "short" },
  "date.abbr": { weekday: "short", month: "short", day: "numeric", year: "numeric" },
  "date.long": { dateStyle: "full" },
  "time.short": { timeStyle: "short" },
  "time.long": { timeStyle: "medium" },
};

/**
 * Patterns for the engine's `system_date`, as host info: text with codes as
 * `the dateFormat` has them (`%d` has two digits, `%#d` as many as needed),
 * and the names of the months and days, one a line. Empty if the browser
 * can't say.
 */
export function systemDateForms(locale = undefined) {
  try {
    // Western digits and months, which the engine can count.
    const base = new Intl.DateTimeFormat(locale).resolvedOptions().locale;
    const forms = {};
    const parts = (options, at) => new Intl.DateTimeFormat(base, { ...options, calendar: "gregory", numberingSystem: "latn", timeZone: "UTC" }).formatToParts(at);
    for (const [name, options] of Object.entries(SYSTEM_FORMS)) {
      const width = name.endsWith(".long") ? "long" : "abbr";
      const month = [];
      const day = [];
      const half = [];
      forms[name] = parts(options, SAMPLE_DATE)
        .map(({ type, value }) => {
          const digits = /^\d+$/.test(value);
          const padded = (code) => (value.length > 1 ? `%${code}` : `%#${code}`);
          if (type === "day" && digits) return padded("d");
          if (type === "month") {
            if (digits) return padded("m");
            for (let m = 0; m < 12; m++) month.push(parts(options, Date.UTC(2027, m, 2)).find((p) => p.type === "month").value);
            return width === "long" ? "%B" : "%b";
          }
          if (type === "weekday") {
            // August 1, 2027 is a Sunday.
            for (let d = 1; d <= 7; d++) day.push(parts(options, Date.UTC(2027, 7, d)).find((p) => p.type === "weekday").value);
            return width === "long" ? "%A" : "%a";
          }
          if (type === "year" && digits) return value.length > 2 ? "%Y" : "%y";
          if (type === "hour" && digits) return Number(value) === 19 ? "%H" : padded("I");
          if (type === "minute" && digits) return "%M";
          if (type === "second" && digits) return "%S";
          if (type === "dayPeriod") {
            for (const hour of [9, 19]) half.push(parts(options, Date.UTC(2027, 2, 2, hour)).find((p) => p.type === "dayPeriod").value);
            return "%p";
          }
          // Some browsers put narrow spaces that scripts wouldn't expect.
          return value.replace(/[\u00a0\u202f\u2009]/g, " ").replaceAll("%", "%%");
        })
        .join("");
      if (month.length) forms[`date.months.${width}`] = month.join("\n");
      if (day.length) forms[`date.days.${width}`] = day.join("\n");
      if (half.length) forms["time.halves"] = half.join("\n");
    }
    return forms;
  } catch {
    return {};
  }
}
