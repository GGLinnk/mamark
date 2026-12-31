/** A failure whose message is the French text to show. */
export abstract class MamarkError extends Error {
  protected constructor(message: string, options?: ErrorOptions) {
    super(message, options);
    this.name = new.target.name;
  }
}
