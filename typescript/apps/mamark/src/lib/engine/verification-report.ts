import { VerificationReportError } from './error/verification-report-error';
import type { Verification } from './verification';

const COUNTS = ['matching_bits', 'total_bits', 'matching_carriers', 'carriers'] as const;

/** The report a verification answered with, refused when a part of it is missing or of another type. */
export function verificationReport(answer: unknown): Verification {
  if (typeof answer !== 'object' || answer === null) throw new VerificationReportError();
  const report = answer as Partial<Verification>;
  if (typeof report.detected !== 'boolean' || !COUNTS.every(count => Number.isFinite(report[count]))) {
    throw new VerificationReportError();
  }
  return report as Verification;
}
