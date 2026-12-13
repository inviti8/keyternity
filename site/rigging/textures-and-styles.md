# Textures and styles

Textures are the images your bones show. Every texture lives in a style, and styles let you swap whole sets of textures to make outfits or skins for the same rig.

## How styles work

A style is a named set of textures. A bone does not point at one image; it remembers a texture **name**. When the rig is drawn, each bone shows the texture with that name from the first active style that has one.

That is what makes styles hot-swappable:

- Put the base art in one style.
- Put an alternative outfit in a second style, using the same texture names for the parts that change.
- Switch the second style on and place it above the first, and those parts change. Switch it off and they change back.

Several styles can be active at once. When more than one active style has a texture with the bone's name, the top-most style wins.

## Open the Styles window

![The Styles window](/img/styles-window.png)

Do either of these:

- In the **Armature** panel, open the **👕 Styles** dropdown and choose **[Setup]**.
- Select a bone, open the **Texture:** dropdown in the **Bone** panel and choose **[Setup]**.

The Styles window has four columns: **Styles**, **Textures**, **Bones** and **Assigned Textures**. Close it with the X in its corner or by pressing <kbd>Esc</kbd>.

## Create a style

1. In the Styles window, click **New** next to **Styles**.
2. Type a name and press <kbd>Enter</kbd>.

All textures must be in a style, so create one before importing images.

To work with a style:

- Click it to select it. The other columns show its contents.
- Click the selected style again to rename it.
- Click the eye beside it to switch it on or off.
- Drag it up or down to change its order.
- Right-click it for **Rename**, **Delete** and **Export**.
- Hover over a style you have not selected to preview its textures.

## Import images

1. Select a style in the Styles window.
2. Open the **New** dropdown next to **Textures** and choose **Import**.
3. Pick one or more images (PNG, JPG or WebP). Each texture is named after its file.

You can also drag PNG or WebP files from your file manager onto the Keyternity window while a style is selected in the Styles window.

### One image or a texture atlas

When you import a single image, the **Importing Texture(s)** window opens.

- If the image is one texture, click **Done**.
- If it is an atlas holding several pieces, drag on the image or click **Add Texture** to mark each piece. Give each a name, and adjust its **L:**, **T:**, **W:** and **H:** values (left, top, width, height) if needed. Then click **Done**.

The atlas image itself is discarded once you are done. To add more pieces from it later, import it again.

### Empty textures

**New > Empty** creates an empty texture in the selected style and lets you name it straight away.

## Assign a texture to a bone

There are three ways.

**From the Bone panel**

1. Select the bone.
2. Under **Texture & Visuals**, open the **Texture:** dropdown and pick a texture. Choose **[None]** to remove it.

If several bones are selected, they all get the texture.

**By dragging in the Styles window**

1. Select a style.
2. Drag a texture from the **Textures** column onto a bone in the **Bones** column.

**From the Assigned Textures column**

Each row lines up with a bone in the **Bones** column and shows the texture that bone uses. Click a row to pick another texture from the selected style, or **[None]**.

In the **Armature** panel, a bone with a texture shows a texture icon after its name. Hover over the icon to see the texture's name. If no active style has a texture with that name, the icon changes and the tooltip says there are no active styles to display.

## Manage textures

In the **Textures** column of the Styles window:

- Hover over a texture to preview it, with its name and size.
- Drag a texture above or below another to change the order.
- Drag a texture onto another style in the **Styles** column to move it there.
- Right-click a texture for **Rename** and **Delete**.

A style cannot hold two textures with the same name.

When you rename a texture, the bones that use it are updated to the new name. To keep the old name on the bones, tick **Keep texture name after renaming** in **Settings > Miscellaneous**.

## Switch styles on and off

Besides the eye in the Styles window, you can switch styles from the main window: open the **👕 Styles** dropdown in the **Armature** panel and click a style. Active styles are marked with an eye.

## Draw order (Z-Index)

Each bone with a texture has a **Z-Index:** under **Texture & Visuals** in the **Bone** panel. Bones with a higher z-index are drawn in front of bones with a lower one.

- Type a number, or drag the field, to change it.
- Click **⬆** beside it to raise this bone's z-index by 1, along with every z-index higher than it. This makes room without changing the order of anything else.

Z-index can be keyed in an animation, so a part can pass in front of or behind another during a move. So can the texture itself: changing a bone's **Texture:** on the **Animation** tab with a frame selected keys the swap at that frame. See [Keyframes](/animation/keyframes).

## Tint

**Tint:** under **Texture & Visuals** colors the bone's texture. Its alpha fades the texture.

## Warnings about textures and styles

When the rig has something to tidy up, a count with a warning sign appears at the right end of the top bar. Click it to open the **Warnings** list. Three of the warnings concern this page:

- **Unused textures:** lists textures that no bone uses. Textures that an animation swaps in count as used.
- **Styles with no textures:** lists empty styles. Click a style's name to open it in the Styles window.
- A line such as "2 bones with Z-index of 5:" lists bones that share a z-index, so their draw order is not defined. Click a bone's name to select it, then change its **Z-Index:** or use **⬆**.

These warnings do not stop you working, but runtimes may have trouble with the rig if you leave them.
