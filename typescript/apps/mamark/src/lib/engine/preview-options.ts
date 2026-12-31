import type { MarkOptions } from './mark-options';

/**
 * The settings of a preview, in source-image coordinates.
 *
 * @remarks
 * No secret or invisible payload enters a preview.
 */
export type PreviewOptions = Omit<MarkOptions, 'key' | 'invisible'> & { max_edge: number };
