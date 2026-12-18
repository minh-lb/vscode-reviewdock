# ReviewDock

Review GitHub Pull Requests and GitLab Merge Requests directly in VS Code.

## Features

- Connect multiple GitHub and GitLab accounts.
- Browse requests and inspect file changes with Unified or Split diffs and Markdown Source or Rich views.
- Add inline and general comments, reply to supported threads, and use available thread actions.
- Edit review details including title, description, assignees, reviewers, and labels.
- View commits, checks, pipelines, and approvals; merge supported requests.

## Get started

Requires VS Code desktop **1.140.0 or newer**. Install **ReviewDock** (`minhluu.reviewdock`) from the Marketplace.

1. Open the ReviewDock Activity Bar view, choose **Add Connection**, select GitHub or GitLab, and enter the provider URL and a personal access token (PAT).
2. Choose **Select Repository**, pick a repository or project, then open a request from the tree.

## Review a request

- **Overview:** Choose **Edit review details** to change the title, description, assignees, reviewers, or labels, then select **Save details**.
- **Changes:** Select a file in the tree to view its diff. Resize or hide the tree; use the chevron beside each filename to collapse or expand its diff. Choose **Load unchanged lines** to reveal more context. Use the file header icons for Markdown Source/Rich and the gear menu for Unified/Split.
- **Comments:** Open **Conversations** to add a general comment, or use the **+** button beside a source line for an inline comment. For supported threads, choose **Reply**, write your response, and select **Send reply**. Use **Resolve thread** or **Delete comment** when available.
- **Commits, Checks, and Approvals:** Open these tabs to review the information returned by your provider.
- **Merge:** Choose **Merge** and confirm the action.

Tokens are stored in VS Code SecretStorage. Requests go directly to your provider. ReviewDock collects no telemetry. Markdown rendering supports a limited subset; available actions depend on the provider and request.

## Build from source

Install Node.js 24 and Rust with the WASM target, then install the compiler version
matching the Rust core's lockfile:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version 0.2.105
npm ci
npm run build
npm test
npm run package
```

ReviewDock bundles the Rust engine for unified diffs, unchanged context, and
GitHub/GitLab comment positions. The VS Code extension host, provider adapters,
SecretStorage and React UI remain in TypeScript. The packaged VSIX is platform
independent and does not require Rust or a separate download. Restart the
development watch command after modifying Rust code.
