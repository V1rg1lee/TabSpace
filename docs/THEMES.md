# Tab bar themes

Open **Settings → Tab bar themes**. Hover over a card or move to it with the keyboard to preview it. Select a card to
apply it to bars that follow the global setting. **Follow app** uses the light, dark or system appearance selected in General.
Windows high contrast takes priority.

To give one group its own palette, open its appearance menu and choose **Tab bar themes**. Choose **Same as the other bars**
to follow the global setting again. A group's explicit accent still marks its active tab and split handles. A workspace
stores the group's colors, so a group with its own theme keeps it even if the palette is later removed from the gallery.

## Create and share

1. Select a starting palette, then **Create a theme**. Select the name to edit it.
2. Select a swatch to open the Windows color picker. The gradient runs along the bar. Set all three stops to the same
   color for a solid bar. The preview adjusts colors that would make text hard to read.
3. **Save and apply** adds a copy and selects it. An identical palette reuses its existing card. Cancel discards the draft.
4. **Export** writes the selected colors and name, without application names, titles, paths or settings.
5. **Import** opens a draft for review. Rename it if another palette uses that name. Only save changes the gallery.

Select a saved custom theme to see its delete action. Deleting it restores **Follow app** for the global selection.

## File format, version 1

A `.tabspace-theme` file is a UTF-8 text file of at most 8192 bytes. It contains no executable code or external assets.
Blank lines and lines beginning with a semicolon are ignored. The first field is the version. The name must be unique,
with 1 to 40 characters. Each color is a six-digit RGB value. Field names are case-sensitive. Duplicate and unknown
fields are rejected.

```ini
tabspace-theme = 1
name = Blue Hour
start = #181836
middle = #342B64
end = #0E455E
active = #394D78
hover = #283A59
text = #FFFFFF
secondary = #C9D8F4
accent = #78EBFF
```

For a shorter file, set `base` to Midnight, Nord, Dracula, Sakura, Forest, OLED, Aurora, Sunset, Graphite or Glacier
and specify just the colors to override. Exports always include all eight colors.

```ini
tabspace-theme = 1
name = Polar night
base = Nord
accent = #FDA4CE
```
