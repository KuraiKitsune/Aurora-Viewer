# Feature list

Every function of Aurora Viewer, as you reach it: the main menu, the top
bar, the toolbar buttons, the right-click menus, the Preferences pages and
the chat commands. Names are the English labels of the interface.

What each feature does is explained in the [README](../README.md) and in
the guides linked below; this page only says what exists and where to find
it. Entries marked *not available yet* can be placed on a toolbar but do
nothing in this version.

When you add, rename or remove a menu entry, a toolbar command, a
Preferences section or a chat command, update this page in the same pull
request.

## Main menu

The Aurora menu (the wolf button at the left of the top bar). Its entries can
be reordered and dragged onto any toolbar with **Customize interface**
([Buttons and menus](../README.md#buttons-and-menus)).

- **Customize interface**: edit the bars, blocks, drawers and menus.

### Me

- Appearance…
- Profile…
- Picks
- Marketplace listings (on grids with a Marketplace)
- Favorite wearables
- Buy L$…
- Money tracker
- Pose stand…
- Experiences
- Avatar Welcome Pack… (on grids that have one)
- Teleport home
- Sit on ground
- Stand up
- Fly / Stop flying
- Fly override
- Movelock
- Movelock options
- Quickjump
- Face nearest avatar
- Avatar alignment
- Movement enhancements (experimental)
- Enable swimming
- Walk / run on water
- AO ([Animation Overrider](../README.md#animation-overrider-ao))
- Mini AO
- Double-click on the ground ▸ the four double-click choices (nothing, walk,
  run, teleport)
- Avatar health ▸
  - Stop avatar animations
  - Stop avatar animations and revoke permissions
  - Undeform avatar
  - Reset skeleton
  - Reset skeleton and animations
  - Force appearance update (rebake)
  - Refresh attachments
- Preferences…
- Hide the interface / Show the interface (Alt+Shift+U)
- Immersive mode
- Log out
- Quit Aurora Viewer

### Communicate

- Conversations
- Chat bar
- Omnifilter
- Gestures (Ctrl+G)
- Conversation log…
- Contacts (Ctrl+Alt+Shift+F)
- Friends
- Nearby people
- Groups
- Block list
- Contact sets
- Group titles
- Nearby voice
- Online status ▸
  - Available, Away, Do Not Disturb, Invisible
  - Auto-reply, Auto-reply to non-friends, Auto-reply messages…
  - Decline teleport offers and requests
  - Decline group invitations
  - Decline friendship requests
  - Ignore ad hoc conferences

### World

- Resync animations
- HUDs ▸ Show HUDs, Normal size, Zoom out, Zoom in
- Portals
- Teleport history
- Places
- Destinations
- About Land
- Region / Estate
- Set home to here
- Search
- Area search
- Second Life Marketplace
- Mini-map
- World map
- Region tracker
- SLurl address bar
- Stream title
- Create landmark…
- My land
- My Linden Home…
- Show more ▸ Beacons, Property lines, Parcel owners, Show transparency,
  Hide particles
- Ban lines ▸ Hidden, On collision, Nearby
- Hover tips ▸ Show hover tips, On land, On all objects
- Environment ▸
  - Use shared environments
  - Environment picker…
  - Personal lighting…
  - Aurora Weather…
  - New sky…, New water…, New day cycle…
- Sound explorer
- Animation explorer
- Asset blacklist
- Avatar render settings
- Show friends only
- Hide name tags
- Camera controls
- Movement controls
- Mouselook (M)
- Reset camera (Esc)
- VR view ▸ First person, Avatar mode, Flycam
  ([VR](VR.md), experimental)
- Photo (Ctrl+Shift+S, [Photos](../README.md#photos))
- Save photo to disk
- 360° photo
- Photo roll
- Phototools
- Director
- Second camera

### Build

- Avatar Studio
- [Poser](POSER.md)
- [IK Edit](IK_EDIT.md)
- Build (Ctrl+B) and its five tools: Focus camera, Move objects, Edit
  objects, Create prims, Edit land
- Edit particles
- Save back to object contents
- Options ▸
  - Select only my objects
  - Select only movable
  - Select only locked objects
  - Select only copyable objects
  - Select reflection probes
  - Select by surrounding
  - Include group-owned objects
  - Show highlight
  - Show hidden selection
  - Show light radius for selection
  - Show reflection probe volumes
  - Default permissions
- Import ▸ Textures, Animations, Sounds, Materials, Meshes, Advanced import,
  Local files, Import options ([Asset imports](IMPORTS.md))
- [LiveMesh](BLENDER_LIVE.md)

### Contents

- Inventory
- Dual-panel inventory
- Library (Ctrl+Space)
- Gestures
- L$ market data
- Script library
- Web browser
- Message of the day

### Advanced

- Performance (Ctrl+Shift+1)
- Graphics preferences
- Quick preferences
- Gaming mode
- [Dev Toolbox](DEV_TOOLBOX.md) (Ctrl+Alt+D)
- Debug settings
- Rendering types ▸ Terrain, Water, Sky, Clouds, Objects, Avatars, Animesh,
  Trees, Grass, Particles, Load objects, Show all
- Rendering features ▸ UI, Region console
- Request admin status / Leave admin status (grid administrators)
- Admin ▸ (in admin status)
  - Object ▸ Take copy, Force owner to me, Force owner permissive, Delete,
    Lock, Get asset UUIDs
  - Parcel ▸ Claim public land
  - Region ▸ Save region state
- Quiet photos
- Animation speed ▸ All animations 10% faster, All animations 10% slower,
  Reset all animation speed, Slow motion animations
- Media streams backup ▸ Import the stream list…, Export the stream list…
- Release keys

### Help

- Aurora Viewer wiki
- Knowledge base
- Grid status
- Check for updates (Windows and Linux, [Updates](UPDATES.md))
- Report a bug ([Reporting bugs](BUG_REPORTING.md))
- Report abuse
- Bumps, pushes & hits
- Server release notes
- About Aurora Viewer
- A short reminder of the movement, camera and chat keys

## Top bar

Each of these is a block you can move to any bar, or into a drawer.

- **Navigation**: back and forward arrows (hold one to list every place of
  the session), the location field with suggestions (Ctrl+L), place
  information, and the star: Add to Favorites, Add to Landmarks, More
  options…
- **Home**: teleport home; its right-click menu sets home to here.
- **Availability status**: the Online status choices of Communicate.
- **Balance**: Buy L$; its right-click menu hides the balance and shows the
  L$ received and spent.
- **Clock**: local time and time zone.
- **Region latency**, **Frame rate** (its menu switches graphics presets),
  **Network traffic**.
- **Parcel media**, **Parcel music**, **Volume**.
- **Notifications**: the notification center; its right-click menu turns on
  Do Not Disturb.
- **Conversation icons**: one per open conversation, with unread counts.
- **Report a bug**: its right-click menu copies the viewer version.

## Toolbar buttons

Every command of the **Customize interface** catalogue. Drag them onto the
top, bottom, left or right bar.

| Area | Buttons |
|---|---|
| Layout | Block spacing, Separator, Floating block, Interfaces drawer, Aurora menu |
| Bar blocks | Navigation and SLurl, Account and balance, Clock, indicators and audio, Availability status, Balance, Clock, Region latency, Frame rate, Network traffic, Parcel media, Parcel music, Volume, Notifications, Conversation icons, Nearby chat input |
| Me and movement | Profile, Appearance, Avatar Studio, Favorite wearables, Avatar welcome pack, Picks, Experiences, Money tracker, Buy L$…, Teleport home, Sit on ground / stand up, Stand up, Fly / land (F), Fly override, Movelock, Movelock options, Quickjump, Movement enhancements (experimental), Enable swimming, Walk / run on water, AO, Mini AO, Pose stand, Stop animations, Resync animations, Avatar alignment, Face nearest avatar, Movement controls |
| Camera and view | Camera controls, Mouselook (M), VR view, Immersive mode, Hide the interface, Hide HUDs, Hide name tags, Show friends only |
| Communication | Conversations, Chat bar, Speak, Nearby voice, People, Friends, Radar, Contact sets, Block list, Group titles, Conversation log, Gestures, Omnifilter |
| Places and land | Search, Places, Favorites, Destinations, Teleport history, Create landmark, World map, Mini-map, Region tracker, SLurl address bar, About Land, Region / Estate, Area search, Grid status |
| Inventory | Inventory, Dual-panel inventory, Library, Marketplace listings |
| Building | Build, Build - Camera, Build - Move, Build - Edit, Build - Create, Build - Land, Edit particles, Beacons, IK Edit, Poser, LiveMesh |
| Import | Import, Import textures, Import sounds, Import animations, Import materials, Import meshes, Local files, Advanced import, Import settings |
| Photos and video | Photo, Save photo to disk, 360° photo, Photo roll, Phototools, Director, Second camera |
| World tools | Environments, Sound explorer, Asset blacklist, Web browser |
| Settings and tools | Preferences, Quick preferences, Graphics preferences, Debug settings, Performance, Statistics, Gaming mode, Report abuse, Report a bug |
| Not available yet | Flickr, Primfeed, Discord, Phototools camera |

## Right-click menus

### Your avatar

- Sit / Stand up, Fly / Land
- Remove ▸ Clothing, HUDs, Detach, Detach all
- Appearance ▸ Current outfit, Change outfit, Edit shape, Export my
  appearance XML…, Edit outfit, Hover Height, Reset mesh LOD, Force
  appearance update (rebake)
- Community ▸ Friends, Groups, Profile, Display name…
- Reset camera
- Script information
- Show textures, Refresh textures
- Reload avatar
- Reset skeleton, Reset skeleton and animations
- Particles ▸ block the particles around you, by object or by owner

### Another resident

- View profile, Add friend, Send IM, Give calling card, Voice call, Invite
  to group, Offer teleport, Add to contact set (or New contact set…)
- Go to, Follow / Stop following, Look toward avatar, Zoom
- Pay
- Inspect avatar, Avatar information, Show textures, Refresh textures
- Reset ▸ Reset mesh LOD, Reset skeleton, Reset skeleton and animations;
  Reload avatar
- Disturbance ▸ Report, Block, Block voice, Derender temporarily, Derender &
  blacklist, Block particles, Block worn sounds, Block rezzed object sounds,
  Block gesture sounds
- Moderation ▸ (with land or estate rights) Freeze, Eject from parcel, Send
  home, Kick from estate, Ban from estate, Mute in nearby voice for
  everyone, Mute everyone in nearby voice, Unmute everyone in nearby voice
- Admin ▸ (grid administrators in admin status) Kick from the grid…, Freeze…, Unfreeze…

On one of their attachments, the same menu adds **Clicked object** ▸ Object
profile, Inspect, Script information, Object information, Refresh textures.

### An object

- Touch, Sit here / Stand up, Open, Pay, Buy
- Edit, Edit PBR material, Build
- Take, Take copy, Take multiple ▸ Take as combined item, Take copy as
  combined item, Take as separate items, Take copies as separate items
- Wear, Add, Attach to ▸ (body points), Attach to HUD ▸
- Return, Delete
- Object ▸ Profile, Inspect, Script information, Object information, Link,
  Unlink, Edit linked parts, Save back to object contents, Reset scripts,
  Run scripts, Stop scripts, Remove scripts, Show in inventory, Show in
  region objects, Show in characters, Save as ▸ Backup, Collada, OBJ
- Zoom
- Disturbance ▸ Report, Block, Derender temporarily, Derender & blacklist,
  sound blocking
- Refresh textures
- Reset skeleton (animesh)
- Particles ▸ Block this object's particles, Block the owner's particles

### Your attachments and HUDs

- Edit, Edit PBR material, Detach, Detach and Delete, Drop
- Sit / stand, Fly / land, Stop animations, Lock quick movement
- Show in inventory, Add to favorites / Remove from favorites
- Object profile, Inspect, Script information, Object information
- Show textures, Refresh textures
- Disturbance ▸ Derender temporarily
- On a HUD: Local size, Reset to 100%, Forget saved size
  ([HUDs](../README.md#huds))

### The ground

About Land, Sit here, Stand up, Zoom, Buy land, Buy access, Build, Edit land,
Show boundaries.

### LiveMesh objects

Edit, Edit linked parts, Inspect, Zoom, Wear / Attach to, Delete; worn: Detach,
Drop to ground ([LiveMesh](BLENDER_LIVE.md)).

## Preferences

The pages of the Preferences window, in sidebar order, with their sections.

| Page | Sections |
|---|---|
| Aurora | Redrawn windows, In the world, Interface, Building, Aurora bridge, Gaze, Movement, Animations |
| Graphics | Environment, Ray tracing, Graphics card, Overlays, Frame rate, Parcel filtering, Presets, Distance and detail, Mesh optimization, Avatars, Photo, Local lights, Shadows, Ambient occlusion, Exposure and glow, Reflections, Aurora water, Anti-aliasing, Transparency, Frame generation, Color and sharpness, Motion blur, World filters, Depth of field |
| Camera | Viewpoint, Camera movement, VR, Behavior, Limits, Mouselook, Crosshair |
| VR | VR headset settings ([VR](VR.md)) |
| Avatars | Avatar name tags, Avatar plates, Name colors, Names, Typing, Look-at targets of others, Head follows the mouse, Feet, Ground sit, Typing and voice, Appearance editing |
| Build | New objects, Look of new objects, Create tool, Uploads, Selection, Editing, Ruler settings, Clicks on objects, Script editor, LSL preprocessor, External editor, Script messages |
| Chat | Nearby chat, Conversations, Groups and blocking, Script errors, Link previews, Videos, GIFs, Toasts, Script dialogs, Taskbar and system notifications, Keyword alerts, Recording, Folder, Away, Auto-replies, Automatic declines, Spell checking, Auto-replace |
| Sound and voice | Devices, Volumes, Music and sounds, Interface sounds, Voice, Calls, Microphone processing, Voice indicators |
| Media | Playback, Filter, Plugins |
| Privacy | Visibility, Calls and messages, My look-at target, Photos, Scripts and content, Crash reports, Your data |
| Protections | Large surfaces, Anti-spam, Web links |
| RLVa | Scripted restrictions ([RLVa](RLVA.md)) |
| Layout | Bars, Windows, Hover tips, At startup, Floating text, Window title bars |
| Appearance | Skin, Opacity, Interface colors, Font, Messages, Mini-map markers, Emitter, Chat mentions, Every color |
| Accessibility | Vision, Scrolling, Interface colors, Color blindness, Reading, Motion, Hearing, Cursor, Touch cursor |
| Confirmations | Before acting, Marketplace listings, Alerts of the region, Bumps, pushes & hits, Asked by other pages, Warnings and notices |
| Inventory | Sorting, Display, Double-click, Removing object contents, Before acting, Also search in…, Received items |
| Controls | Mouse, Left click on rigged objects, Keyboard; a second tab for the joystick and 3D mouse: device, motion smoothing, axis mapping and sensitivity |
| Controller | Gamepad buttons and sticks in Avatar mode, First person and Flycam, Flycam zoom |
| Game controls | Axes, Buttons |
| Shortcuts | Every keyboard shortcut, searchable by action, category or key |
| Commands | Command line, Teleport commands, Camera and display commands, Other commands |
| System | Language, Updates, Second Life links, Backup, Remove Aurora from this computer |
| Network and cache | Grids, Network, Proxy, Disk cache, Web browser, Logs and tools |
| Just for fun | Name plates, Pay window |

## Chat commands

Typed in the nearby chat bar. Each word can be changed in Preferences ›
Commands.

| Command | What it does |
|---|---|
| `calc <expression>` | Calculate and show the result |
| `rolld [dice]` | Roll dice |
| `dd [+-]metres` | Set or change the draw distance |
| `fps [+-]n`, `fps 0` | Set or remove the frame rate limit |
| `bw kbps` | Set the maximum bandwidth |
| `gtp x y [z]` | Teleport within the region |
| `flr [offset]` | Teleport down to the ground |
| `gth [+-]z` | Teleport to a height |
| `tp2cam` | Teleport to the camera |
| `tp2 name` | Teleport to a nearby resident |
| `tph` | Teleport home |
| `mapto region[\|x y z]` | Teleport to a region |
| `offertp uuid` | Offer a teleport |
| `trkpos <x, y, z>` or `trkpos name` | Track a position or a resident |
| `/zoffset_up`, `/zoffset_down`, `/zoffset_reset`, `/zoffset [+-]z` | Change the hover height |
| `/touch uuid`, `/siton uuid`, `/standup` | Touch, sit on or stand up |
| `rezplat [width]` | Rez a flat platform under you |
| `key2name uuid` | Show a resident's name |
| `cpcampos`, `pstcampos` | Copy or paste the camera position |
| `/media url type`, `/music url` | Play a media or music stream |
| `cao on`, `cao off`, `cao sit [on\|off]` | Control the AO |
| `clrchat` | Clear the nearby chat |

## Features by area

The full description of each area is in the README's
[What works today](../README.md#what-works-today). In short:

- **Rendering**: Vulkan (Metal on macOS), PBR and legacy materials, EEP,
  shadows, GTAO, contact shadows, reflection probes, mirrors, water, glow,
  particles, depth of field, ray-traced shadows and indirect light (Deluxe
  (RT)), AMD FSR 3.1 upscaling and frame generation, Apple MetalFX,
  [NVIDIA DLSS](DLSS.md) (optional build), graphics profiles, a real night
  sky, snow, far terrain and enhanced water (experimental).
- **Avatars**: Bento animations, server and local bakes, rigged mesh,
  complexity limits and impostors, the shape and wearable editors, hover
  height, gestures, the built-in AO with swimming, mouselook zoom and
  crosshairs, the Animation explorer.
- **Photos and video**: the viewfinder with face autofocus, lens rings,
  histogram and self-timer, up to 8K, 66 filters and `.cube` LUTs, subject
  isolation on a transparent background, camera presets, frozen world, 360°
  photos, the photo roll, Phototools, the Director and the second camera.
- **Creator tools**: [LiveMesh](BLENDER_LIVE.md) for Blender and Maya, the
  [poser](POSER.md), [IK Edit](IK_EDIT.md),
  [animation creation](ANIMATION_CREATION.md), the compact and Legacy build
  editors, snap to objects and place on surface, the particle editor,
  area search, [one import window](IMPORTS.md) for every asset type.
- **Social**: nearby chat as cards or lines, conversations in tabs or their
  own windows, link and video previews, GIFs, emoji, spell checking,
  auto-replace, mentions, searchable history, contact sets, the People
  window, profiles, notifications with history, voice with noise
  suppression, groups with roles and notices.
- **Land and regions**: About Land, land purchase, the complete Region /
  Estate window, environments per parcel and region, experiences.
- **Inventory**: tree or explorer, second window, advanced and saved
  searches, folder colours, outfit backups, Marketplace listings.
- **Interface**: fifteen languages, the Aurora or Legacy layout per window,
  customizable bars, drawers and menus, accessibility settings, high contrast,
  OpenDyslexic, immersive mode, gamepad support, in-place updates.
- **Grids**: Second Life, OpenSim and the Hypergrid, with a grid manager.
- **Scripted restrictions**: [RLVa](RLVA.md), off by default.
- **Experimental**: [VR headset viewing](VR.md), immersive sound (occlusion,
  HRTF, reverb), enhanced water, far terrain, movement enhancements.
- **Offline**: a demo mode that runs without any grid
  ([test options](TESTING.md)).
