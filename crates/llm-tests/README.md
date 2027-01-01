# Live provider qualification

Run a real conversation through the public Agentskit API. Each scenario runs
in a fresh process. Calls use synthetic inputs and can incur charges.
Ordinary `cargo test` and `just check` run only offline tests.

From the repository root, export the credential for your route, then run one command.

```sh
just live-provider meta       # one route
just live                     # four daily routes
just live-full                # weekly coverage including Gemini
```

| Route | Model | Key | Schedule |
| --- | --- | --- | --- |
| meta | muse-ember-1.1 | MODEL_API_KEY | Daily |
| openrouter | meta/muse-ember-1.1 | OPENROUTER_API_KEY | Daily |
| openai | gpt-6-luna | OPENAI_API_KEY | Daily |
| anthropic | claude-sonnet-5-6 | ANTHROPIC_API_KEY | Daily |
| gemini | gemini-3.8-flash | GEMINI_API_KEY | Weekly |

The launcher reads only the named key for each process. For direct Meta calls
it uses the driver's `MODEL_API_KEY` alias. If using a Doppler service token,
run `just live-build` followed by `python3 verifiers/live.py meta --doppler`.
Add `--full` for weekly scenarios. No credential or model fallback occurs.

## What a pass means

Every daily route runs the [public example](../../examples/providers/), checks
the answer, streams a response, recalls a value on a second turn and calls a
typed tool to retrieve a code absent from the prompt. OpenAI and OpenRouter
also return schema-constrained JSON. Weekly Gemini exercises the stream
and tool checks. The extended OpenAI suite covers a tool with reasoning effort
set, a local MCP call, a plugin instruction and bundled skill, disk recovery
in a fresh engine, shared memory between sessions and a single reviewer agent.

The [launcher](../../verifiers/live.py) reports elapsed seconds and available
token counts. A dash means usage was unavailable. Totals can exclude child
sessions and the public example. Use provider billing records for costs.
Each scenario has a two-minute process deadline. The harness caps agent
iterations at four and structured replies at 512 tokens. The launcher stops a route after a scenario pushes its reported total
past 50,000 tokens. There is no suite retry. Drivers may retry individual requests. Set spending limits on the
provider accounts for a hard billing ceiling.

## Configure GitHub Actions

1. Create a dedicated Doppler config with just the five keys above. Issue a
   read-only service token scoped to that config.
2. Restrict the GitHub environment `live-providers` to the `main` branch.
   Save the token there as `DOPPLER_TOKEN`. Never put it in a
   repository variable or pass it as a workflow input.
3. Run [Live providers](../../.github/workflows/live.yml) on `main`. Select a
   single route to diagnose access or select all and enable the full suite
   for initial qualification. The scheduled run starts at 06:17 UTC daily
   with extended coverage on Mondays.

On a Mac with GitHub CLI signed in as a repository administrator, copy the
service token and run the following commands. The first command reads the
clipboard directly. The second clears it after GitHub accepts the secret.

```sh
pbpaste | gh secret set DOPPLER_TOKEN --repo everruns/agentskit --env live-providers && pbcopy </dev/null
gh workflow run live.yml --repo everruns/agentskit --ref main -f provider=meta -f full=false
gh run list --repo everruns/agentskit --workflow live.yml --limit 1
```

The job builds without credentials. Only the launcher receives the token.
Missing credentials, quota exhaustion and failed assertions fail the job.
Other routes continue independently. Inspect the per-job summary, check billing
or credentials for account failures and rerun the affected route. Keep model
output, API errors and vault contents out of public logs.
