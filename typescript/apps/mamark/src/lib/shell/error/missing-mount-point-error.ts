/** The page holds no element to mount the application in. */
export class MissingMountPointError extends Error {
  constructor(readonly elementId: string) {
    super(`Application mount point is missing: #${elementId}`);
    this.name = new.target.name;
  }
}
