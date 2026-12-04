# Publishing graphlava

How releases reach PyPI (`graphlava`) and npm (`@graphlava/node` plus one
`@graphlava/node-<target>` package per platform). The workflow is
`.github/workflows/publish.yml`; it builds with `python-wheels.yml` and
`node.yml`, so a package is uploaded only after the same tests CI runs on
every PR have passed for the release commit.

## One-time setup

### 1. GitHub environments

`publish.yml` runs its upload jobs in the environments `pypi` and `npm`. Create
both, allow deployments from `main` (manual dry runs) and from tags `v*`:

```sh
REPO=Volland/graphlava
for env in pypi npm; do
  gh api -X PUT "repos/$REPO/environments/$env" \
    -F 'deployment_branch_policy[protected_branches]=false' \
    -F 'deployment_branch_policy[custom_branch_policies]=true'
  gh api -X POST "repos/$REPO/environments/$env/deployment-branch-policies" -f name=main -f type=branch
  gh api -X POST "repos/$REPO/environments/$env/deployment-branch-policies" -f name='v*' -f type=tag
done
```

Optional: in Settings → Environments → `pypi` / `npm`, add yourself under
*Required reviewers* so every upload waits for a click.

### 2. PyPI: trusted publishing (no token)

1. Sign in at <https://pypi.org> (create an account if needed) and turn on 2FA.
2. Account settings → **Publishing** → *Add a new pending publisher* → GitHub:
   - PyPI project name: `graphlava`
   - Owner: `Volland`
   - Repository name: `graphlava`
   - Workflow name: `publish.yml`
   - Environment name: `pypi`
3. Save. The first successful run creates the project; the pending publisher
   becomes a normal trusted publisher. No secret is stored in GitHub.

### 3. npm: the `graphlava` organization and a first-publish token

npm trusted publishing can only be set on a package that already exists, so
the first release uses a token, and later releases use OIDC.

npm is restricting tokens that bypass 2FA. For 0.1.0-alpha.3 the CI token was
refused (`E404` on the first `PUT`), so that release was published from a
maintainer's machine instead: download the `bindings-*` artifacts of the
publish run, pack the 7 packages with the tag's version, and
`npm publish <tgz> --access public --tag alpha` each one (per-target packages
first), answering the 2FA prompt. After that, step 4 removes the need for any
token.

1. Sign in at <https://www.npmjs.com>, turn on 2FA (Account → Two-Factor
   Authentication).
2. Create the scope: avatar → **Add Organization** → name `graphlava` → the
   free plan (public packages). The packages are published as `@graphlava/...`.
3. Create the token: avatar → **Access Tokens** → *Generate New Token* →
   **Granular Access Token**:
   - Name: `graphlava-ci-first-publish`
   - Expiration: 7 days (enough for the first release)
   - Bypass two-factor authentication: **on** (CI cannot answer a 2FA prompt)
   - Packages and scopes → Permissions: **Read and write**, select
     *All packages* (the packages do not exist yet)
   - Organizations: `graphlava` → no access needed
   - Copy the token (`npm_...`); it is shown once.
4. Store it in the `npm` environment, not as a repository secret:

   ```sh
   gh secret set NPM_TOKEN --env npm --repo Volland/graphlava   # paste the token
   ```

### 4. After the first npm release: switch to trusted publishing

For each of the 7 packages (`@graphlava/node`, `@graphlava/node-linux-x64-gnu`,
`-linux-arm64-gnu`, `-linux-x64-musl`, `-darwin-arm64`, `-darwin-x64`,
`-win32-x64-msvc`): npmjs.com → the package → **Settings** → *Trusted
Publisher* → GitHub Actions → organization or user `Volland`, repository
`graphlava`, workflow filename `publish.yml`, environment `npm`. Optionally
set *Publishing access* to "Require two-factor authentication and disallow
tokens".

Then remove the token from GitHub and revoke it on npmjs.com:

```sh
gh secret delete NPM_TOKEN --env npm --repo Volland/graphlava
```

## Releasing

1. Bump `[workspace.package] version` in `Cargo.toml` (e.g. `0.1.0-alpha.3`),
   update `CHANGELOG.md`, merge to `main`.
2. Optional dry run: Actions → **publish** → *Run workflow* on `main` with
   "dry run" ticked. It builds everything, runs `twine check` and
   `npm publish --dry-run`, and uploads nothing.
3. Tag and push:

   ```sh
   git tag v0.1.0-alpha.3 && git push origin v0.1.0-alpha.3
   ```

   The tag must equal `v` + the Cargo version or the run stops. The same tag
   also triggers `release.yml` (GitHub Release with the C FFI archives).

Versions: PyPI gets the PEP 440 form (`0.1.0a3`). npm gets `0.1.0-alpha.3`
under the dist-tag taken from the pre-release name (`alpha`, `beta`, `rc`),
so `npm install @graphlava/node` keeps resolving to the last stable release;
use `npm install @graphlava/node@alpha` for pre-releases. Re-running a release
skips versions that are already uploaded.
