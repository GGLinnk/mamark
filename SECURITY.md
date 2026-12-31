# Security policy

Mamark processes highly sensitive images.  
It is an early implementation: do not rely on it alone to control the disclosure of an identity document.

## What it does and does not guarantee

- The applications send no image to a server and collect no usage data.
- The host of the web application sees the visit, never the image, the text or the secret key.
- The secret is not written in the image, only a tag derived from it.
- The marks deter opportunistic reuse.
- They are not guaranteed to survive cropping, face replacement, heavy compression, cloning or AI repainting.
- A verification checks the tag of one message and key, not the authenticity or completeness of the image.

## Handling

Treat source images, exported images, secret keys and screenshots of them as sensitive.  
Make one copy per recipient and keep your original unmarked.  
A watermark never makes a file safe to publish.

## Reporting

Use the private vulnerability reporting of GitHub if the repository has it enabled.  
Never attach a real identity document to an issue: reproduce the failure with a synthetic image.

## Not done yet

- Fuzzing of hostile images and fonts.
- Tests of the marks against transformations and forgery.
- A cryptographic audit and an independent review of image forensics.
