# Contributing to Blud

We welcome fixes, new device support, clearer docs and reports from people who use Blud. A one-line fix is a perfectly good pull request.

## Can I use AI?

Yes. We use AI too. You're welcome to use it to write code, investigate bugs or draft tests. Before you open a PR, read the diff, make sure you can explain it and check that it works. Tell us what you tested and where you still need help.

## Test with your earbuds

Check [existing issues](https://github.com/askpext/blud/issues) for your model. If someone already reported it, a reply with your results helps us verify the fix. Otherwise, use **Not connecting?** in Blud to start a report.

Here's an example of a useful reply.

> Blud 1.1.1 on Windows 11 recognizes my OpenRun Pro by Shokz. The connection status changes when I turn them off. Windows shows 70% battery, but Blud shows a dash.

Include firmware if you know it. Leave personal names, Bluetooth addresses and serial numbers out of reports, screenshots and test data.

## Add a device

- **Recognition** starts in [the catalog](src/catalog.rs). Use the name shown in Bluetooth settings. Test that it matches and that a similar unrelated name doesn't. Check the [report tests](src/report.rs) to keep personal suffixes out of reports.
- **Controls** need a [model-specific adapter](src/protocol.rs). Include the source of the command format and tests with sanitized example packets. A brand match alone should never send a command. If you don't have the hardware, ask for a tester and say which controls still need verification.

## Open a pull request

1. Fork Blud and create a branch from `main`. Keep each PR focused on one change.
2. For code changes, follow the [build instructions](ENGINEERING.md#build-from-source). Run `cargo test --locked` and try the affected behavior with `cargo run --release --locked` when possible. For docs, preview the Markdown and check the links.
3. Open a PR against [askpext/blud](https://github.com/askpext/blud/pulls). Link the issue if there is one, explain what changed and share your test results. For hardware tests, include the model and operating system. A screenshot helps with visual changes.
