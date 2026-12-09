## What and why

<!-- One subject per PR. Link the issue for features. -->

## Checklist

- [ ] `make check` passes (fmt, clippy `-D warnings`, tests)
- [ ] New behaviour has unit tests that use a temp home, never the real one
- [ ] Layering: `account` imports no feature; a feature imports `account` only; `commands` wires them
- [ ] Files stay under ~300 lines; no `utils`/`helpers` modules
- [ ] Privacy: no credentials, tokens, chats or history are read, copied, linked or logged
- [ ] Claude.app's signed files are never modified

## Evidence

```text
paste terminal output or a screenshot of the Dock here
```
