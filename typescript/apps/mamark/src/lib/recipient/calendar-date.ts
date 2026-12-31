/** Length of `YYYY-MM-DD`. */
const ISO_DATE_LENGTH = 10;

/** Whether the text is a date of the calendar, written `YYYY-MM-DD`. */
export function validDate(written: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(written)) return false;
  const date = new Date(`${written}T00:00:00.000Z`);
  return Number.isFinite(date.getTime()) && date.getUTCFullYear() > 0
    && date.toISOString().slice(0, ISO_DATE_LENGTH) === written;
}
