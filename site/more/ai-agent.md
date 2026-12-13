# AI agent

Keyternity can let an AI agent, such as Claude Code, work on the rig you have open. The agent can help with skinning and with dialog and lip sync, and you review what it did before you save.

This works through a small server (an MCP server) that Keyternity runs on your own computer while it is open. It is off until you turn it on, and it is in the desktop app.

## What the agent can do

### Skinning help

- **Read the rig**: its bones and meshes, and how each mesh is weighted.
- **Look at pictures** of the art, with bones, wireframe or a bone's weights drawn over it.
- **Assign drawn parts to bones.** It outlines a part, such as a forearm, a lock of hair or a bag, and gives it to the bone it should follow, blending where parts meet.
- **Test-pose the rig.** It bends a copy of the rig and looks at the result to find folds and stretching. Your rig is not changed by a test pose.
- **Fix what the tests show**: re-blend a pinched joint, smooth a rough area, or adjust single vertices.
- **Change bone envelopes and bone lengths**, which the automatic weights are based on.

The agent cannot add bones or change a mesh's shape. If the rig needs either, it should say so in its report.

Meshes need to exist before the agent can skin them. See [Meshes](/rigging/meshes) and [Skinning](/rigging/skinning).

### Dialog and lip sync

- **Speak a line** with a voice and place it on an animation, or **place an audio file** from your computer.
- **Lip-sync** a line on the rig's mouth, from its words or from its loudness.
- **Key expressions**, such as a smile or raised brows, on top of the lip sync.
- **Set up the mouth** automatically if it has not been set up yet.

See [Audio and lip sync](/animation/audio-and-lip-sync) and [Voices](/animation/voices) for what these features do.

### A review page at the end

When it finishes, the agent can make a review page and open it in your browser. It shows the rest pose, the test poses with any folds or stretching noted, weight views of chosen bones, lip-synced lines as strips of frames with their words, and the agent's own notes. Click a picture to enlarge it.

The page is one file, saved next to your rig as `<rig>_review.html`. If the rig has not been saved yet, it goes in Keyternity's data folder as `review.html`.

## Connecting an agent

![Settings: Agent](/img/settings-agent.png)

These steps are for Claude Code. You need it installed first.

1. In Keyternity, click **Settings** in the top bar and open the **Agent** tab.
2. Tick **Agent access**, then click **Apply**.
3. Open **Settings › Agent** again. It now shows "Running at" followed by an address, and under "To connect Claude Code, run this once in a terminal:" a command.
4. Click **Copy Command**.
5. Paste the command into a terminal and run it. You only do this once.

For other agents, the same tab shows the address and the header to use, on the line that begins "Other MCP clients".

If the tab shows "Couldn't start", the reason follows it. Try another **Port**, then **Apply**. If the port is already in use, Keyternity tries the next nine by itself, so the address may end in a different number from the one you typed.

## Working with the agent

1. Open the rig in Keyternity and leave the window open, not minimized. The agent works on the rig that is open.
2. In the agent, say what you want, for example "skin the character" or "add this dialog and lip-sync it". Add anything it should know, such as "keep the bag rigid", or the script and who says each line.
3. Watch the rig change in Keyternity as it works.
4. Read the review page, then check the rig yourself.
5. Keep what you like, undo what you do not, and touch up the rest with the usual tools.
6. Save when you are happy with it.

The server also offers two ready-made prompts, `skin_character` and `lip_sync_dialog`, that walk the agent through each job.

If the art or the bone hierarchy is unclear, a good agent asks you instead of guessing. Answer in the agent's own window.

Some things the agent cannot start for you:

- **The Kokoro voice** has to be installed first. Generate one line yourself in the **Dialog** window; that downloads it. System voices work without it.
- **Listening to audio to get its words** needs a Whisper model, which you install from the **Lip Sync** window. Without one, give the agent the line's text.

## Safety

- **It is off by default.** Nothing can connect until you tick **Agent access**. Untick it and click **Apply** to stop the server.
- **It runs on this computer only.** The server listens on the local address `127.0.0.1`, which other computers on your network cannot reach, and it only runs while Keyternity is open.
- **It needs a token.** The command you copied contains a secret token, and Keyternity refuses requests without it. Requests from web pages are refused as well. Treat the command like a password.
- **You can change the token.** Click **Regenerate Token**, then **Apply**. Agents set up with the old token can no longer connect until you run the new command.
- **You can make it look-only.** Tick **Read-only** and the agent can look at the rig (rig data, pictures, test poses) but not change it.
- **Its edits are ordinary edits.** Each change the agent makes is an undo step, like one of your own. It does not save the file. Review the work and save, or do not.
- **Save first.** Save your rig before a long agent session, so you have a version to go back to.
- **Audio files.** The agent can place an audio file from your computer on an animation, and that audio is then stored inside the rig file.
- **Paid voices.** If you have turned on paying for hosted voices, an agent that picks a hosted voice spends from your wallet. Tell it which voice to use, or leave paying off. See [Voices](/animation/voices).
- **The agent itself is a separate program.** Keyternity runs the server locally, but the agent you connect has its own terms for what it sends to its provider. The rig data and pictures it asks for go to that agent.
