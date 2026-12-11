# Bins and Organization

Bins are named collections of clips. They can have an emoji, a theme-safe text color, saved ordering, and an optional Transform.

Use **Parent Bin** when creating or editing a manual or Smart Bin to place it beneath another Bin. Choose **No parent** to keep it at the root. A parent groups its children in navigation and pickers. It does not assign the parent's clips, apply its Smart Bin rule or Transform, or pass down protection, concealment, or hotkeys. A Bin cannot become its own parent or move beneath one of its descendants. Trees can be eight Bins deep, including the root.

## Manual Bins

Drag a clip onto a manual Bin or use the multi-select Bin picker in the clip viewer. A clip can belong to several manual Bins at once. The picker adds and removes individual memberships without disturbing the others, and the selected clip shows its complete Bin list.

Older libraries may still carry one primary-Bin compatibility pointer, but it does not limit current organization: persisted membership records are authoritative and manual Bins can overlap freely. The GUI, CLI, Full Backup, History and Organization transfer, Revision History, Search, and Activity use those same assignment records.

When deleting a Bin, choose what happens to its clips:

- **No Bin** — keep clips and remove the Bin relationship;
- **Trash** — move affected clips to Trash;
- another manual Bin — reassign them atomically.

If the operation cannot finish, the Bin and clip relationships remain unchanged.
Deleting a parent promotes its direct children to the deleted Bin's parent in their current order. The clip choice above affects only clips assigned to the deleted Bin.

Manual Bins can protect every assigned clip without changing any clip's explicit protection setting. Inherited protection applies immediately on assignment and disappears when the clip leaves its last protecting Bin, unless the clip is also explicitly protected or has an assigned hotkey. When several Bins protect a clip, it remains protected until it leaves all of them. The Protected collection and `is:protected` search include explicit, hotkey, and inherited protection. Smart Bins cannot confer protection because their membership is computed dynamically.

## Smart Bins

Smart Bins match Clip Type, Content Type, File Format, or Source. Choose a known value or enter a custom stable ID or name, then match it exactly with **is** or partially with **contains**. Multiple conditions can match any or all.

Each axis follows its Functionality setting. Disabling Clip Types, Content Types, File Formats, or Sources makes related conditions inactive without deleting the Smart Bin. Re-enable the feature to restore matching; rescan History to backfill derived Content Types and File Formats.

Smart Bins are computed views, so clips are not manually dropped into them. Older rules that used Capture Method, raw text, extensions, or file locations remain compatible but are no longer offered for new rules.

Default first-launch Bins are:

- **Projects**, a manual Bin for organizing clips into a collection;
- **From Browsers**, a Smart Bin that combines clips captured from common browsers.

These defaults demonstrate manual and calculated organization without duplicating the Clip Type and Content Type collections in the main navigation.

The versioned rule shape used by the GUI, CLI, and portable transfer files is documented in [Smart Bin Rule Contract](Smart-Bin-Rule-Contract.md).

## Ordering

Bins appear in parent-first order. Siblings have a saved order, and moving one within its parent does not reorder other branches. Existing root order is imported from the sidebar's saved order when the updated app first opens. Per-Bin clip order remains separate. Parent relationships and sibling order are included in Full Backup and History and Organization transfer files. Invalid parent relationships reject an import or restore before it changes the live library.

In the sidebar, drag a Bin vertically to reorder it. Move horizontally while dragging to change its depth or place the whole branch under another parent. The tree previews the new position and depth while dragging, then saves the move on release. Chevrons appear only when the tree has children. Click one to collapse or expand a branch. Each collapsed branch is remembered across launches and included in Full Backup and Full Restore. Flat Bin lists keep their original spacing.

## Bin Transforms

A Bin may run one saved Transform when a clip enters it. The original content and previous Bin can be recovered from Revision History when revisions are enabled.

## Clip hotkeys

Assign a global hotkey from the selected clip's detail view to paste that exact clip into the last external target. Assigning a hotkey explicitly protects the clip. Removing the hotkey leaves protection in place; remove the hotkey before explicitly unprotecting the clip.
