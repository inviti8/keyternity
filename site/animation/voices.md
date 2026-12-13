# Voices

The Dialog window turns typed lines into spoken audio. Type a line, pick a voice and generate it: the result is placed on the timeline and lip-synced. Voice generation is in the desktop app.

## The Dialog window

To open it, select an animation and click **Dialog** in the timeline's toolbar, next to **+ Audio**. Dialog lines belong to the animation that is selected.

### Generate a line

1. Move to the frame where the line should start.
2. Click **+ New line**.
3. Type what is said, punctuation and all.
4. Choose the line's language, then a voice from the list beside it.
5. Set **Speed** if you want the line slower or faster.
6. Click **Generate**.

While the line is being made, the window shows **Speaking…** (or the download progress, the first time a voice needs one). One line is generated at a time.

When it finishes, the audio appears as a clip on the timeline, starting at the line's frame, with its own [audio lane](/animation/audio-and-lip-sync). If the rig has a mouth, the clip is lip-synced on the line's words straight away.

To remove a line, click **✕** at the right of its **Generate** button. This also removes its clip and its lip sync.

### Takes

Every generation is kept as a take, so you can try a line several times and pick the best one.

- After the first take, the button reads **Another take**. Each click adds a new take and puts it to use.
- Takes are listed under the line, newest first, with the voice, speed and length. A filled dot (●) marks the take in use.
- Click **▶** to listen to a take.
- Click **Use** to switch to a take. It replaces the line's clip, and the lip sync follows it.
- Click **✕** to delete a take. If you delete the take in use, the newest remaining take is used instead. If none is left, the line's clip and lip sync are removed.

Takes are saved in the `.skf` with the rig, so you can come back and swap them later.

### How the line gets lip-synced

The take in use is lip-synced on the line's text, in the line's language, onto the rig's mouth: a face rig, viseme shapes, or a drawn mouth. If the rig has no mouth yet, the clip is still placed, just without lip sync. See [Audio and lip sync](/animation/audio-and-lip-sync) for setting up a mouth.

To adjust the result, click **Lip** on the clip's audio lane. There you can change the mouth, the settings and the viseme poses, then **Regenerate**.

Some voices report exactly when each word is spoken. Their takes are marked **word timings**, and lip sync uses those times. For other voices, the words are timed from the speech found in the audio.

## Voice sources

The voice list has four kinds of voice.

| Source | Runs on | Needs |
| --- | --- | --- |
| Kokoro | This computer | A download the first time |
| **This computer** | This computer | Nothing extra on Windows and macOS |
| **Chatterbox (clones a reference clip)** | This computer | uv, and a large install the first time |
| **Chatterbox (hosted)** | The hosted voice service | An internet connection, and payment for GPU time |

### Kokoro

[Kokoro](https://huggingface.co/hexgrad/Kokoro-82M) voices run on your computer through [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx). They are the default for a new line.

The first Kokoro line downloads sherpa-onnx's tool and the Kokoro model, each checked against its published checksum. The **Generate** button's tooltip shows the size of the download. After that, Kokoro works offline.

Kokoro voices are listed for the line's language. There are American and British English, French and Brazilian Portuguese voices. For other languages, use one of the other sources.

In **Settings › Voices** you can choose between two Kokoro models. The full model is faster on most computers; the int8 model is a smaller download. A ✓ marks a model that is already downloaded.

### This computer

These are the voices already installed on your computer, listed under **This computer**. Nothing is downloaded.

- **Windows:** the installed Windows voices. These give exact word timings.
- **macOS:** the system's voices.
- **Linux:** espeak-ng, if it is installed.

### Chatterbox on this computer

[Chatterbox](https://github.com/resemble-ai/chatterbox), by Resemble AI, can speak in a voice cloned from a short reference clip (see [Cloned voices](#cloned-voices)), or in its own voice.

It is optional and heavier than the other sources:

- It needs uv installed. The first time, uv installs Chatterbox and PyTorch, which is several GB.
- It is slow without a GPU.
- Its audio carries Resemble AI's imperceptible watermark.

In **Settings › Voices**, **Run with** sets what runs it: uv (the default), or the path of a Python that already has `chatterbox-tts` installed.

### Chatterbox (hosted)

The same Chatterbox model, run on a GPU by the hosted voice service instead of your computer. Use it when your computer is too slow for Chatterbox or you do not want the large install.

Things to know before you use it:

- The line's text, and the voice reference clip if the line uses a cloned voice, are sent to the service.
- After a quiet spell, the first line can take a few minutes while a GPU starts. The lines after it are quick.
- GPU time is paid for. See [Paying for hosted voices](#paying-for-hosted-voices).
- It does not speak Lithuanian. Use a voice from **This computer** for Lithuanian lines.

### Chatterbox options

When a line uses either Chatterbox voice, two more controls appear:

- **Voice** chooses who speaks: **Chatterbox's own** voice, or one of the rig's cloned voices.
- **Emotion** sets how expressive the delivery is. 0.5 is neutral; higher is more expressive, and faster.

Chatterbox has no true speed control. For the hosted voice, **Speed** nudges the pacing; Chatterbox on this computer does not use it.

## Cloned voices

A cloned voice is a named reference clip that Chatterbox imitates. Cloned voices are kept with the rig, and the clip is saved in the `.skf`. Both Chatterbox sources can speak in them.

::: warning Consent
Only clone a voice with its owner's consent. Keyternity asks you to confirm this for every voice you add, and will not add the voice without it. Keyternity ships no real people's voices.
:::

To add a cloned voice:

1. In the Dialog window, open the **Voices** section.
2. Click **Clone a voice…** and pick a clean clip of the voice, 5 to 20 seconds long (wav, mp3, flac or ogg).
3. Give the voice a **Name**.
4. Tick **I have this voice's owner's consent to clone it**.
5. Click **Add**.

To use it, set a line's voice to one of the Chatterbox sources, then pick the cloned voice under **Voice**.

In the **Voices** section, **▶** plays a voice's reference clip and **✕** removes the voice. Lines that used a removed voice need another one before they can be generated again.

## Paying for hosted voices

The local voices (Kokoro, **This computer** and Chatterbox on this computer) cost nothing to use. Only **Chatterbox (hosted)** is paid for, because it runs on the service's GPUs.

Payment works like this:

- You pay for **GPU time**, not per line. A payment buys a window of GPU time, which starts with the first line it speaks.
- You pay in **USDC** on the **Stellar** network.
- You pay from **a wallet of your own**. Keyternity made this wallet on your computer, and nobody else holds its keys.
- The price is set by the service. Keyternity shows the current price in **Settings › Voices** and never pays more than the limit you set.

Paying is **off** until you turn it on. While it is off, nothing is ever paid: a hosted line stops with a message that states the price and points you to the setting.

### Set up the wallet

1. Open **Settings** and choose **Voices**.
2. Under **Wallet**, click **Copy** next to the wallet's **Address**.
3. From an exchange or another Stellar wallet, send that address a little XLM (about 2, for Stellar's fees and reserve) and some USDC.
4. Click **Refresh**. **Balance:** shows what the wallet holds, and **Price:** shows what the service currently charges and for how many minutes.

A new wallet shows as empty until XLM arrives.

### Turn on paying

1. In **Settings › Voices**, tick **Pay for GPU time from this wallet**.
2. Set **At most** to the most you are willing to pay for one window.
3. Click **Apply**.

From then on, when the hosted service asks for payment, Keyternity pays its price from the wallet without asking each time, and the line is generated. If the service asks for more than your **At most** amount, the payment is refused, not made, and the line stops with a message.

Untick **Pay for GPU time from this wallet** at any time to stop all payments.

::: warning
Payments are sent by Keyternity straight from your wallet on the Stellar network. Check the **Price:** shown in Settings and set **At most** before you turn paying on, and keep only as much in the wallet as you mean to spend on voices.
:::

If something goes wrong after a payment was sent, the message under the line includes the payment's transaction ID. Keep it if you need to ask for [support](/more/support).

### Keep the wallet safe

The wallet is kept on this computer. Its recovery words are its backup, and also the key to spending it.

- Click **Show recovery words** and write the words down somewhere safe. Anyone with these words can spend the wallet, so never share them.
- If the wallet on this computer is ever lost, the recovery words are how you get it back.

To use a wallet you already have, click **Restore another wallet…** and enter its 12 or 24 recovery words, or its secret key (starting with S). This replaces the current wallet, so write down the current wallet's words first if it holds anything. The same recovery words open the same wallet in Inkternity.

### Other Settings › Voices options

![Settings: Voices](/img/settings-voices.png)

| Option | What it does |
| --- | --- |
| The Kokoro model list | Chooses the Kokoro model: full, or the smaller int8. |
| **Address** and **Key** (under **Hosted voices**) | The hosted service to use. Leave both blank for the defaults. |
| The network list after **At most** | The Stellar network payments are made on: **Public**, or **Testnet** for testing. |
| **Run with** (under Chatterbox) | What runs Chatterbox on this computer: uv, or a Python with `chatterbox-tts`. |

Click **Apply** to save changes. See [Settings and shortcuts](/more/settings-and-shortcuts) for the rest of the settings.
