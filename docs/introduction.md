---
title: Introduction
weight: 1
---

This package receives webhooks in Laravel Rust. It authenticates each request, lets a profile decide whether to process it, stores accepted calls, and dispatches your job through Laravel's queue.

The default validator checks a hexadecimal HMAC-SHA256 signature over the original body. Your application controls the signature validator, webhook profile, response, storage model and processing job. Several endpoints can use different policies and secrets.

Start with [installation and setup](installation-and-setup.md), then [usage](usage.md). See [customizing the package](customizing-the-package.md) for each extension point.
