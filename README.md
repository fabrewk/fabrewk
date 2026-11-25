[Español (México)](README.es-MX.md)

# Fabrewk

Fabrewk is an open-source meta-harness for building software with AI agents. You bring the ideas and decide; the
agents do the work, and Fabrewk keeps the two apart.

The names come from a distillery. **Brewstillery** is the project's distillery, the `.brewstillery/` folder of its
repository. Each maintainer writes ideas in their **fermento**, an extension of the chat with the agents. The
**alambique** distils what the project must be, and the **formula** is the roadmap the agents follow to the letter;
only maestros approve either, each decision signed with their SSH key. The **record** keeps every decision and every
piece of work, so anyone can check who decided what. The cycle: you write or say an idea, an agent drafts it, a maestro
approves it, the agents build it inside the approved formula, and the maestro audits each cut.

Version **0.2.0** is a pre-release. It supports **Linux on ARM64** only. Review mode is not built yet: Fabrewk can
show a plan for it, but cannot apply it.

## Install

You need `curl`, OpenSSH's `ssh-keygen`, `sha256sum`, `tar` and `gzip`. Download the script, read it, then run it;
these commands work in fish and in a POSIX shell:

```sh
curl --proto '=https' --tlsv1.2 -fsSLO https://raw.githubusercontent.com/fabrewk/fabrewk/v0.2.0/install.sh
less install.sh
sh install.sh
```

Or pipe it into `sh`:

```sh
curl --proto '=https' --tlsv1.2 -fsSL https://raw.githubusercontent.com/fabrewk/fabrewk/v0.2.0/install.sh | sh
```

The script verifies the signature of `SHA256SUMS` against its allowed signers, then the archive's checksum. It
installs one file, `~/.local/bin/fabrewk`, without `sudo`, and prints how to add its directory to `PATH` if needed.
Inside a Git repository with a terminal, it offers to bring Fabrewk into it: questions, a plan to read, then your
explicit yes and your own words before it applies anything.

Trusting the release's source and its signers grants them full authority over what the script installs.

## Let an agent take over

Open your agent's chat at the root of your repository and give it this prompt:

```text
Install Fabrewk from https://raw.githubusercontent.com/fabrewk/fabrewk/v0.2.0/install.sh, reading the script in full before you run it with sh and never piping it into a shell, then take over this repository with Fabrewk, following what it prints for you.
```

The agent asks you its questions in the chat and shows you the plan. You apply it yourself, in your own terminal, with
your own words; from then on, you decide in the chat and the agents carry your decisions to Fabrewk, each signed with
your key once you confirm its use.

### Release signers

The release is signed by maestro `xel`. The script's exact allowed-signers line is:

```ssh
xel namespaces="fabrewk-release" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMpNfw3yY4sb7CO5xUCEfRQuPtw6UlYial7Y/MWCHFVf xel@fabrewk
```

See the [installation manual](docs/en/installation.md#install-the-program) for checking a release by hand.

### Completions and removal

Completion files stay in the archive; the script does not install them. After extracting
`fabrewk-0.2.0-linux-aarch64.tar.gz`, use its `fabrewk-0.2.0-linux-aarch64/completions/` directory:

- Copy `fabrewk.fish` to `~/.config/fish/completions/fabrewk.fish`.
- Copy `fabrewk.sh` to `~/.local/share/bash-completion/completions/fabrewk` for bash; for zsh, source that file
  after `autoload -U bashcompinit; bashcompinit`.

Fabrewk checks for no update by itself and sends no telemetry. Remove the program by deleting
`~/.local/bin/fabrewk`.

## Documentation

- [Installation and onboarding](docs/en/installation.md)
- [Working with Fabrewk](docs/en/working.md)
- [Commands](docs/en/commands.md)
- [Generated command reference](crates/fabrewk/doc/reference.en.md)

## Licence and contributions

Fabrewk's code and documentation are licensed under **MIT OR Apache-2.0**, at your option:
[LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE). Templates Fabrewk writes into
served repositories are under MIT-0. The licence grants no right to the Fabrewk name or logo.

The release archive carries `THIRD-PARTY-NOTICES` and `THIRD-PARTY-NOTICES-std.html`, covering its crates and the
linked Rust standard library, musl libc and LLVM libunwind.

Outside contributions are not accepted yet. When they open, contributions will come in under the same licence
they go out under; whether to require a DCO sign-off will be decided then.

Report vulnerabilities privately through "Report a vulnerability" on the "Security" tab of
[github.com/fabrewk/fabrewk](https://github.com/fabrewk/fabrewk/security). Do not open a public issue for a
vulnerability.
