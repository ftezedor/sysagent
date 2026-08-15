# SysAgent

> **Built for people who live in the terminal.**

**A terminal companion for SysAdmins that combines local knowledge with Large Language Models to simplify Linux administration.**

SysAgent helps Linux System Administrators work more efficiently by translating natural language into shell commands, explaining complex operations, caching previous responses, and providing fast access to operational knowledge directly from the terminal.

---

## Why SysAgent?

Every SysAdmin knows the feeling.

You remember *what* you need to do, but not necessarily *how* to do it.

- Was it `journalctl` or `systemctl`?
- How do I list failed Kubernetes pods?
- What's the `find` syntax to locate files larger than 1GB?
- Which `kubectl logs` options do I need?

The solution usually looks like this:

```
Terminal
    ↓
Google
    ↓
Stack Overflow
    ↓
Documentation
    ↓
Copy command
    ↓
Back to terminal
```

That constant context switching breaks your concentration and interrupts your workflow.

**SysAgent was created to eliminate that friction.**

Instead of searching documentation, simply ask:

```bash
$ @ show top cpu processes

$ @ how do I list failed kubernetes pods?

$ @ explain journalctl

$ @ find files larger than 1GB
```

**Stop searching. Stay in the terminal.**

---

# Design Principles

SysAgent is built around a few simple principles.

- Built for people who live in the terminal.
- Stay in the terminal.
- Reduce cognitive load.
- Prefer local knowledge over remote AI.
- Keep the user in control.
- Be fast.
- Be predictable.
- Use AI only when it adds value.
- Feel native to the shell.

---

# Features

Current capabilities include:

- Natural language → Linux shell commands
- Command explanation
- Local command cache
- Interactive confirmation before execution
- CLI + daemon architecture
- Unix Domain Socket communication
- SQLite cache
- OpenAI support
- Groq support
- Markdown rendering for AI responses

---

# Architecture

```
                 ┌─────────────┐
                 │     CLI     │
                 └──────┬──────┘
                        │
                Unix Domain Socket
                        │
                 ┌──────▼──────┐
                 │   Daemon    │
                 └──────┬──────┘
                        │
        ┌───────────────┼────────────────┐
        │               │                │
        ▼               ▼                ▼
 Local Cache      AI Providers      Configuration
    SQLite       OpenAI / Groq
```

The daemon is responsible for:

- caching previous responses;
- communicating with AI providers;
- processing requests;
- returning formatted responses to the CLI.

---

# How It Works

```
Natural Language
        │
        ▼
 Local Knowledge
        │
   Cache Hit?
   │         │
 Yes        No
 │           │
 ▼           ▼
Return     LLM
              │
              ▼
     Store in Cache
              │
              ▼
          User
```

Whenever possible, SysAgent uses locally cached knowledge before contacting an LLM, reducing latency and API usage.

---

# Shell Integration

SysAgent is designed to feel like a natural extension of your shell.

Add the following function to your `~/.bashrc`, `~/.zshrc` or `~/.profile`:

```bash
@ () {
    sysagent "$@"
}
```

Reload your shell:

```bash
source ~/.bashrc
```

Now interacting with SysAgent becomes as natural as using any Unix command.

```bash
$ @ show top cpu processes

$ @ explain iptables

$ @ why is nginx consuming memory?

$ @ show docker logs

$ @ find all failed kubernetes pods
```

The goal is simple:

**Make SysAgent feel like part of your shell.**

---

# Installation

> **Coming soon**

Installation instructions will be available once the project reaches its first public release.

---

# Examples

### Command generation

```bash
$ @ show top 5 cpu processes
```

↓

```bash
ps aux --sort=-%cpu | head -6
```

---

### Command explanation

```bash
$ @ explain journalctl -u nginx
```

↓

Detailed explanation of each command option.

---

### Kubernetes

```bash
$ @ how do I list failed pods?
```

↓

Returns the appropriate `kubectl` command together with an explanation.

---

# Roadmap

## Current

- [x] CLI
- [x] Daemon
- [x] SQLite cache
- [x] OpenAI integration
- [x] Groq integration
- [x] Natural language → commands
- [x] Command explanation

## Next

- [ ] Structured AI responses (JSON schema)
- [ ] Safety Engine
- [ ] Command validation
- [ ] Local knowledge base
- [ ] Semantic cache
- [ ] Multiple AI providers

## Future

- [ ] Context-aware assistance
- [ ] Plugin architecture
- [ ] Docker plugin
- [ ] Kubernetes plugin
- [ ] AWS plugin
- [ ] Git plugin
- [ ] Troubleshooting workflows
- [ ] Learning user preferences
- [ ] Offline mode

---

# Philosophy

SysAgent is **not** another chatbot.

It doesn't try to replace the System Administrator.

It doesn't try to automate every decision.

Instead, it acts as an operational companion that helps experienced professionals stay focused on their work while reducing the cognitive overhead of remembering commands, flags and procedures.

---

# Contributing

Contributions, ideas and discussions are always welcome.

If SysAgent helps you stay in the terminal and reduce operational friction, we'd love to hear your feedback.

---

# License

Licensed under the Apache License 2.0.

See the `LICENSE` file for details.
