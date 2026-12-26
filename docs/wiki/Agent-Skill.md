# Share clips with an agent

Select one or more clips and open the context menu, or open a Bin’s context menu. Choose **Share with agent…**, review the exact text, and choose **Save JSON…**. Use a new filename in a private folder. Attach that file to the agent request.

For Codex, copy the repository’s `skills/pasted` directory to `$CODEX_HOME/skills/pasted` (by default `~/.codex/skills/pasted`). The reader requires Python 3 and uses the standard library. For example, attach the file and ask “Use $pasted to compare the proposed fixes in these clips.”

A share contains up to 100 selected clips or one Bin’s current direct members, including Smart Bin matches. It does not follow child Bins or future changes. Select fewer clips if the selection exceeds 100 items or the encoded file exceeds 256 KiB.

- Only plain text is included. The export omits Trash, concealed clips, images, file clips, and clips classified as credentials, payment cards or JWTs. Classification cannot identify every secret. Review the text before sharing.
- The file contains no library IDs, paths from file records, names, notes, sources, OCR, transcripts, or revision history. Text itself may contain private information.
- Anyone with the file can read it. It is unencrypted and remains readable after App Lock or changes to the library. Delete it when finished. Once shared, the agent provider may retain a copy.
- The skill reads only the supplied file. It does not need access to the app or library. To enforce isolation for an agent with shell access, expose only the export in the agent’s workspace and keep the library and CLI outside its permissions.

## CLI

Run an export yourself with exactly one selector. The CLI uses the same text and size rules as the app. It requires confirmation with `--yes`, creates a new file, and reports the included count. Use the app for a preview.

```sh
pasted agent export selection.json --ids 7,19 --yes --json
pasted agent export research.json --bin 3 --yes --json
```

The v1 file has the form `{"format":"pasted.agent.v1","clips":["First","Second"]}`. Order follows the supplied IDs or Bin order. The reader can filter these texts with `--find` and always keeps their original positions.
