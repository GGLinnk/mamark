/** The report of the engine on the invisible mark of an image. */
export interface Verification {
  /** Whether enough bits and carriers agree with the identity. */
  detected: boolean;
  /** Bits of the tag that agree, out of `total_bits`. */
  matching_bits: number;
  total_bits: number;
  /** Share of the carriers that agree, as a ratio. */
  matching_carriers: number;
  /** Number of image blocks read. */
  carriers: number;
}
