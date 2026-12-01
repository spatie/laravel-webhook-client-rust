---
title: Storing attachments
weight: 6
---

Laravel extracts multipart uploads to temporary files. Validate your endpoint's upload fields with Laravel's `UploadedFile` type, then turn each upload into an `Attachment` using `Attachment::from_upload(&file).await`. Pass the resulting slice to `processor.process_with_attachments(request, &attachments).await`.

The package stores the original filename, detected MIME type, byte length and base64 content in the dedicated attachments column. Nested or repeated upload fields can be flattened into this slice. Your custom model can keep field names or other metadata when needed. `Attachment::bytes()` restores the bytes without leaking a temporary file. Treat filenames as untrusted metadata, never filesystem paths.

Set `config.store_attachments = false` to omit attachments from storage. Files remain separate from `payload`, so an ordinary input field called `attachments` is never overwritten.

The framework's public request API does not enumerate arbitrary upload fields. An application therefore declares the upload shape using native validation, rather than having this package guess it. Laravel does not retain a multipart body's original bytes. Use a sender-specific signature validator that authenticates its documented multipart signature or authorization header; the default body HMAC validator rejects requests without original bytes.

Keep Laravel's upload and request-size limits enabled. Base64 adds about a third to stored content size. Do not accept unbounded uploads.
