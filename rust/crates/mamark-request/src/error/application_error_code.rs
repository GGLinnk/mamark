numbered_codes! {
    /// Stable number of a cause only the application meets.
    ///
    /// The C ABI returns none of them.
    /// A published number never changes its meaning.
    ApplicationErrorCode {
        /// The request body does not start as an image request.
        RequestHeader = 601,
        /// The request body is longer than any request.
        RequestBodyTooLarge = 602,
        /// The encoded request is longer than the encoding of the largest one.
        EncodedRequestTooLarge = 603,
        /// The decoded request is longer than any request.
        DecodedRequestTooLarge = 604,
        /// The request is shorter than the lengths it announces.
        TruncatedRequest = 605,
        /// The bytes to save do not start as a PNG.
        NotPngExport = 606,
        /// The JSON around an encoded request cannot be read.
        UnreadableEnvelope = 607,
        /// The request announces another version of the transport.
        UnsupportedTransferVersion = 608,
        /// The limit of an encoded request cannot be computed.
        TransferLimitOverflow = 609,
        /// The text of an encoded request is not Base64.
        UnreadableEncoding = 610,
        /// The task of an export did not end.
        ProcessingTask = 701,
        /// The task of a verification did not end.
        VerificationTask = 702,
        /// The task preparing a preview did not end.
        PreparationTask = 703,
        /// The task drawing a preview did not end.
        RenderingTask = 704,
        /// The task closing a preview did not end.
        CleanupTask = 705,
        /// The task saving an export did not end.
        ExportTask = 706,
        /// The preview session cannot be reached.
        PreviewStateUnavailable = 707,
        /// No further preview session can be numbered.
        PreviewSessionLimit = 708,
        /// The preview session asked for is closed or replaced.
        PreviewSessionExpired = 709,
        /// The chosen destination cannot be opened.
        OpenDestination = 710,
        /// The PNG cannot be written to the destination.
        SaveDestination = 711,
        /// The written PNG cannot be flushed to the destination.
        FinishSave = 712,
    }
}
