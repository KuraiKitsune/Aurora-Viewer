# Feature list

Every function of Aurora Viewer, where to find it and what it does: the main
menu, the top bar, the toolbar buttons, the right-click menus, the
Preferences pages and the chat commands. Names are the English labels of
the interface.

Longer explanations are in the [README](../README.md) and the guides linked
below. Entries marked *not available yet* can be placed on a toolbar but do
nothing in this version.

When you add, rename or remove a menu entry, a toolbar command, a
Preferences section or a chat command, update this page in the same pull
request.

## Main menu

The Aurora menu is the wolf button at the left of the top bar. Every entry
can be moved inside the menu or dragged onto a toolbar
([Buttons and menus](../README.md#buttons-and-menus)).

- **Customize interface**: enters the editing mode of the bars and opens the
  command catalogue, to add, move, group, fold into drawers or remove
  buttons and menu entries, and to load or save complete layouts.

### Me

Your avatar, your account and your movement.

- **Appearance…**: opens the Appearance window: wear, add or take off
  outfits and items, edit the current outfit, group outfits in folders,
  back them up to a file and restore them. Greyed while you sit if a script
  forbids standing.
- **Profile…**: opens your own profile, to read and edit it.
- **Picks**: opens your profile on its Picks, the places you recommend.
- **Marketplace listings**: opens the merchant window that lists, stocks,
  activates and unlists your Marketplace items. Shown on grids with a
  Marketplace.
- **Favorite wearables**: a window of the clothes and attachments you marked
  as favourites, to wear or take them off in one click.
- **Buy L$…**: opens the purchase of Linden dollars, with the estimate of
  its cost before you confirm.
- **Money tracker**: lists the L$ you received and paid during the session,
  with who and when.
- **Pose stand…**: holds your avatar still in a stand pose, with a list of
  poses and a ground lock, so you can adjust attachments. Greyed while
  seated.
- **Experiences**: the experiences you allowed, blocked, administer,
  contribute to or own, each with its profile one click away.
- **Avatar Welcome Pack…**: the grid's page of starter avatars. Shown on
  grids that have one.
- **Teleport home**: teleports you to your home location.
- **Sit on ground**: sits your avatar where it stands. Greyed when a script
  restriction forbids sitting.
- **Stand up**: stands your avatar up from a seat or the ground.
- **Fly / Stop flying**: takes off or lands. Takeoff is greyed where flight
  is forbidden or a script restriction prevents it.
- **Fly override**: lets you fly over land that forbids flying. The first
  use explains the risk of a ban from that land.
- **Movelock**: holds your avatar's position when you stop, so pushes and
  scripts cannot move it. Walking releases the hold, which comes back when
  you stop.
- **Movelock options**: chooses how Movelock holds you: the Aurora bridge
  (the classic method), or a native sit that keeps your AO's standing
  animation.
- **Quickjump**: jumps and lands without waiting for the pre-jump and
  landing animations.
- **Face nearest avatar**: turns your avatar toward the closest resident.
- **Avatar alignment**: the Compass window, to turn your avatar to an exact
  heading.
- **Movement enhancements (experimental)**: settings for running, flight,
  passing obstacles, walking on water and swimming.
- **Enable swimming**: your avatar swims in water instead of walking on the
  bottom.
- **Walk / run on water**: your avatar stays on the water's surface.
- **AO**: opens the Animation Overrider, which replaces the standard
  animations (stand, walk, sit, fly, swim…) with the ones of your sets
  ([Animation Overrider](../README.md#animation-overrider-ao)).
- **Mini AO**: a small panel with the set, previous / next animation, auto
  cycle and the AO switch.
- **Double-click on the ground** ▸ what a double click on the ground does:
  nothing, walk there, run there or teleport there.
- **Avatar health** ▸ repairs for an avatar that looks or moves wrong:
  - **Stop avatar animations**: stops every animation playing on you.
  - **Stop avatar animations and revoke permissions**: also takes back the
    animation permissions objects hold on you.
  - **Undeform avatar**: resets your skeleton and plays an animation that
    puts deformed bones back, seen by everyone.
  - **Reset skeleton**: puts your bones back to their default positions.
  - **Reset skeleton and animations**: also restarts your animations.
  - **Force appearance update (rebake)**: asks the grid to rebuild how
    others see your outfit.
  - **Refresh attachments**: asks again for every object you wear, to bring
    back ones the region lost track of.
- **Preferences…**: opens the Preferences window ([Preferences](#preferences)).
- **Hide the interface / Show the interface** (Alt+Shift+U): hides every
  window and bar, or brings them back.
- **Immersive mode**: hides the interface except the chat; faint buttons
  bring back name tags, hide your HUDs or leave the mode.
- **Log out**: ends the session and returns to the login screen.
- **Quit Aurora Viewer**: logs out and closes the viewer.

### Communicate

Chat, people and your availability.

- **Conversations**: the window of nearby chat, private messages, group
  chats and conferences, with the Contacts tab.
- **Chat bar**: shows or hides the nearby chat input at the bottom of the
  screen.
- **Omnifilter**: rules that hide, rewrite or answer chat and messages that
  match them.
- **Gestures** (Ctrl+G): the gesture manager, to activate, play, create and
  edit gestures (animations, sounds, chat and waits, with chat triggers and
  shortcuts).
- **Conversation log…**: every conversation of the account, newest first,
  with a filter and actions on each one.
- **Contacts** (Ctrl+Alt+Shift+F): your friends, groups and contact sets.
- **Friends**: the People window on your friends.
- **Nearby people**: the People window on the residents around you (the
  radar).
- **Groups**: the People window on your groups.
- **Block list**: the residents and objects you blocked, to unblock them.
- **Contact sets**: your own groupings of residents, with their colours and
  markers.
- **Group titles**: every title of every group in one list, and which title
  you wear in which region.
- **Nearby voice**: who is in your voice channel and who is speaking.
- **Online status** ▸ how you appear and what you accept:
  - **Available**, **Away**, **Do Not Disturb**, **Invisible**: your
    availability, shown to others. Do Not Disturb answers IMs with
    your Do Not Disturb reply; Invisible hides from your friends that you
    are online.
  - **Auto-reply**, **Auto-reply to non-friends**: answer messages with your
    saved reply, to everyone or to non-friends only.
  - **Decline teleport offers and requests**, **Decline group invitations**,
    **Decline friendship requests**: refuse them automatically.
  - **Ignore ad hoc conferences**: conference invitations do not open.
  - **Auto-reply messages…**: edits the replies these modes send.

### World

The places you visit, what you see in them and your camera.

- **Resync animations**: restarts every animation around you at the same
  moment, so couples' and dancers' animations line up.
- **HUDs** ▸ **Show HUDs** hides or shows the HUDs you wear (Alt+Shift+H);
  **Normal size**, **Zoom out** and **Zoom in** change their scale.
- **Portals**: opens a walk-through portal to a place; walk, run or fly
  through it to teleport. Only you see it.
- **Teleport history**: the places you teleported to, to go back.
- **Places**: your favourites, landmarks and teleport history in one
  window, with parcel pictures.
- **Destinations**: the grid's Destination Guide of popular places.
- **About Land**: the parcel you stand on: owner, rules, access, media,
  sound, environment and objects, and its settings if you manage it.
- **Region / Estate**: the region and estate: information for everyone,
  and the management pages for estate managers (people and bans, scripts,
  physics, environment, terrain, covenant…).
- **Set home to here**: makes this place your home. Greyed where you may
  not set home.
- **Search**: one search for residents, places, events, groups and
  classifieds.
- **Area search**: finds the objects rezzed around you by name, owner,
  creator, group or UUID, with filters, and lets you inspect, zoom to or
  copy them.
- **Second Life Marketplace**: the Marketplace web site in its own window,
  signed in. Shown on grids with a Marketplace.
- **Mini-map**: a small map of the region with buildings, parcels, avatars
  and your camera.
- **World map**: the map of the grid, with people, events, land for sale,
  your home and a teleport to the place you pick.
- **Region tracker**: watches the regions you add, with their maturity and
  how many avatars are in them.
- **SLurl address bar**: a field to copy the address of your location or
  type one to go to.
- **Stream title**: the title the parcel's radio plays now and the ones it
  played before.
- **Create landmark…**: saves a landmark of this place in a folder you
  choose.
- **My land**: the parcels you and your groups own.
- **My Linden Home…**: opens the Linden Homes page. Shown on grids that
  have it.
- **Show more** ▸ overlays on the world:
  - **Beacons**: markers on scripted, physical, sound and particle sources
    and on media.
  - **Property lines**: the lines between parcels.
  - **Parcel owners**: colours the land by who owns it.
  - **Show transparency**: highlights invisible and transparent faces in red.
  - **Hide particles**: stops drawing particles.
- **Ban lines** ▸ when the walls of parcels you may not enter appear:
  **Hidden**, **On collision** or **Nearby**.
- **Hover tips** ▸ **Show hover tips** turns on the tips that name what is
  under the pointer; **On land** and **On all objects** choose where they
  show.
- **Environment** ▸ the sky, water and light:
  - **Use shared environments**: drops your own sky and returns to the
    region's or parcel's.
  - **Environment picker…**: chooses a sky, water or day cycle for yourself.
  - **Personal lighting…**: adjusts the sun, moon and light just for you.
  - **Aurora Weather…**: weather drawn by Aurora on your screen only.
  - **New sky…**, **New water…**, **New day cycle…**: create environment
    settings in your inventory.
- **Sound explorer**: lists the sounds playing around you and which object
  plays them, to preview, stop or block them.
- **Animation explorer**: shows which object or resident plays an
  animation on you, previews it on a stand-in, and stops it, revokes the
  object's permissions or blocks it.
- **Asset blacklist**: the objects and residents you derendered, with the
  way to show them again.
- **Avatar render settings**: the residents you chose to always or never
  render fully.
- **Show friends only**: hides every avatar except your friends.
- **Hide name tags**: hides the names over avatars.
- **Camera controls**: on-screen buttons to orbit, pan and zoom the camera,
  with saved camera positions.
- **Movement controls**: on-screen buttons to walk, turn, jump, crouch and
  fly.
- **Mouselook (M)**: first-person view, the mouse turning your avatar.
- **Reset camera (Esc)**: brings the camera back behind your avatar.
- **VR view** ▸ looks at the world in an OpenXR headset, from your avatar's
  eyes (**First person**), behind it (**Avatar mode**) or as a free camera
  (**Flycam**). Experimental, viewing only ([VR](VR.md)).
- **Photo** (Ctrl+Shift+S): the photo mode and its viewfinder
  ([Photos](../README.md#photos)).
- **Save photo to disk**: takes a photo with the last settings and saves it
  straight to your disk.
- **360° photo**: takes a full panorama around the camera, saved as an
  image that panorama viewers can turn.
- **Photo roll**: the last photos of the session, to upload, e-mail or
  delete one.
- **Phototools**: the settings that matter to photographers (light, shadows,
  depth of field, quality) in one window.
- **Director**: lays out a camera track in the world and plays it with the
  interface hidden, to film.
- **Second camera**: a window that keeps showing your avatar from a camera
  of its own while the main camera looks elsewhere.

### Build

Creating and editing objects, avatars and animations.

- **Avatar Studio**: frames your avatar in a dressing-room camera to look at
  it from every side, without moving it for others.
- **Poser**: poses yourself, your animesh or consenting avatars joint by
  joint, for photos; saves poses and exports them as BVH
  ([Poser](POSER.md)).
- **IK Edit**: poses your skeleton with IK chains, limb holds and
  animation layers, as a base for animations ([IK Edit](IK_EDIT.md)).
- **Build (Ctrl+B)**: opens the build tools. Its five tools can also be
  chosen directly:
  - **Focus camera**: points and zooms the camera on what you click.
  - **Move objects**: drags objects you may move.
  - **Edit objects**: selects objects to move, rotate, stretch and edit
    their shape, textures, contents and permissions.
  - **Create prims**: rezzes new prims where you click.
  - **Edit land**: selects parcels and terraforms land you may edit.
- **Edit particles**: shapes a particle effect on your selected object,
  live, then writes the script into it or copies it.
- **Save back to object contents**: puts an edited object back into the
  object it was rezzed from. Greyed unless such an object is selected.
- **Options** ▸ how selection and editing behave:
  - **Select only my objects**, **Select only movable**, **Select only
    locked objects**, **Select only copyable objects**, **Select reflection
    probes**: limit what a click or rectangle selects.
  - **Select by surrounding**: a selection rectangle takes only what it
    wholly surrounds, not what it touches.
  - **Include group-owned objects**: lets "only my objects" take your
    groups' objects too.
  - **Show highlight**, **Show hidden selection**, **Show light radius for
    selection**, **Show reflection probe volumes**: what is drawn around a
    selection.
  - **Default permissions**: the permissions given to everything you create
    or upload.
- **Import** ▸ uploads assets from your disk ([Asset imports](IMPORTS.md)):
  **Textures**, **Animations**, **Sounds**, **Materials**, **Meshes**;
  **Advanced import** opens the full import window; **Local files** shows
  textures from your disk in the world without uploading them; **Import
  options** sets how uploads behave.
- **LiveMesh**: shows your Blender or Maya mesh in the world while you edit
  it, with nothing uploaded ([LiveMesh](BLENDER_LIVE.md)).

### Contents

Your inventory and other content.

- **Inventory**: your inventory window, as a tree or, widened, as an
  explorer with details and filters.
- **Dual-panel inventory**: opens a second inventory panel beside the
  first, to move items between faraway folders.
- **Library** (Ctrl+Space): a quick library of textures, materials, objects,
  animations, sounds, notecards, landmarks and scripts kept in
  `#Aurora/Aurora Library`.
- **Gestures**: the gesture manager.
- **L$ market data**: the Linden dollar exchange's market page in your
  browser. Shown on grids with a Marketplace.
- **Script library**: the LSL script library of the Second Life wiki in
  your browser.
- **Web browser**: the built-in web browser on your home page.
- **Message of the day**: shows the grid's message of the day again.

### Advanced

Tools for diagnosis, power users and grid staff.

- **Performance (Ctrl+Shift+1)**: the resource monitor: frame time and what
  each part of the viewer costs in processor, graphics card, memory, network
  and disk.
- **Graphics preferences**: opens Preferences on its Graphics page.
- **Quick preferences**: a small window with the settings worth a button.
- **Gaming mode**: the viewer steps back so another game or heavy program
  runs well, and stays logged in: the world stops drawing, the viewer runs
  at a low frame rate (lower still when minimised or covered) and in-world
  media stop.
- **Dev Toolbox** (Ctrl+Alt+D): the debug tools, each with an identifier a
  developer can ask you to press ([Dev Toolbox](DEV_TOOLBOX.md)).
- **Debug settings**: every setting of the viewer by its internal name.
- **Rendering types** ▸ stops drawing a kind of thing (Terrain, Water, Sky,
  Clouds, Objects, Avatars, Animesh, Trees, Grass, Particles) to see behind
  it or find what costs the frame; **Load objects** pauses or resumes
  loading objects; **Show all** draws everything again.
- **Rendering features** ▸ **UI** hides the whole interface for a clean
  view (Ctrl+Alt+F1); **Region console** is the simulator console of
  estate managers.
- **Request admin status / Leave admin status**: grid administrators enter
  or leave their admin powers in the region (Ctrl+Alt+G).
- **Admin** ▸ grid administrators' actions in admin status: on objects
  (**Take copy**, **Force owner to me**, **Force owner permissive**,
  **Delete**, **Lock**, **Get asset UUIDs**), on parcels (**Claim public
  land**) and on the region (**Save region state**).
- **Quiet photos**: no shutter sound and no photo animation when you take a
  photo.
- **Animation speed** ▸ plays every animation **10% faster** or **10%
  slower**, in **slow motion**, or **resets** the speed. Seen by you only.
- **Media streams backup** ▸ **Import the stream list…** and **Export the
  stream list…** of your saved music streams, in the file format other
  viewers use.
- **Release keys**: makes the region release every key scripts took, for a
  broken vehicle, weapon or HUD that holds the arrow keys.

### Help

- **Aurora Viewer wiki**: this wiki.
- **Knowledge base**: the grid's help pages.
- **Grid status**: the grid's current incidents and maintenance.
- **Check for updates**: looks for a new version now (Windows and Linux,
  [Updates](UPDATES.md)).
- **Report a bug**: opens the project's bug form, with the details of the
  viewer ([Reporting bugs](BUG_REPORTING.md)).
- **Report abuse**: reports a resident, object or place to the grid, with a
  screenshot.
- **Bumps, pushes & hits**: who bumped you, pushed you with a script or hit
  you with an object, newest first.
- **Server release notes**: the release notes of the region's server
  version.
- **About Aurora Viewer**: the version, your system and the licences.
- At the end, a reminder of the movement, camera and chat keys.

## Top bar

Each block can be moved to any bar or into a drawer.

- **Navigation**: back and forward arrows through the places of the session
  (hold one to list them all); the location field, with suggestions as you
  type (Ctrl+L); the place information button; the star, to add the place
  to Favorites or Landmarks.
- **Home**: teleports you home; its right-click menu sets home to here.
- **Availability status**: your online status and its choices (as in
  Communicate › Online status).
- **Balance**: your L$, opening Buy L$; its right-click menu hides the
  amount (for streaming) and shows the L$ received and spent.
- **Clock**: your local time and time zone, or the grid's time.
- **Region latency**: the delay to the region's server.
- **Frame rate**: frames per second; its menu switches graphics profiles.
- **Network traffic**: what the viewer downloads.
- **Parcel media**, **Parcel music**: play or stop the parcel's video and
  radio; the media button lists every media around you.
- **Volume**: the master volume and the volume of each kind of sound.
- **Notifications**: the notification center with its history; its
  right-click menu turns Do Not Disturb on or off.
- **Conversation icons**: one icon per open conversation, with its unread
  count.
- **Report a bug**: opens the bug form; its right-click menu copies the
  viewer version.

## Toolbar buttons

Every command of the **Customize interface** catalogue, to drag onto the top,
bottom, left or right bar. A button does the same as the menu entry of the
same name.

### Layout

| Button | What it does |
|---|---|
| Block spacing | A gap between blocks, fixed or stretching to fill the bar |
| Separator | A line between buttons inside a block |
| Floating block | A new block that floats over the world, anywhere on the screen |
| Interfaces | A drawer with the bundled and saved interface layouts |
| Aurora menu | The main menu (the wolf) |

### Bar blocks

| Button | What it does |
|---|---|
| Navigation and SLurl | Back / forward, location field, place information and the star |
| Account and balance | Your status and L$ balance together |
| Clock, indicators and audio | Clock, latency, frame rate, traffic and the audio buttons together |
| Availability status | Your online status |
| Balance | Your L$ balance |
| Clock | Local or grid time |
| Region latency | The delay to the region |
| Frame rate | Frames per second, with the graphics profiles |
| Network traffic | What the viewer downloads |
| Parcel media | Play or stop the parcel's video |
| Parcel music | Play or stop the parcel's radio |
| Volume | The volume sliders |
| Notifications | The notification center |
| Conversation icons | One icon per open conversation |
| Nearby chat input | The nearby chat field, movable to any edge |

### Me and movement

| Button | What it does |
|---|---|
| Profile | Your profile |
| Appearance | The Appearance window |
| Avatar Studio | The dressing-room camera on your avatar |
| Favorite wearables | Your favourite clothes and attachments |
| Avatar welcome pack | The grid's starter avatars |
| Picks | Your recommended places |
| Experiences | Your experiences |
| Money tracker | L$ received and paid this session |
| Buy L$… | Buy Linden dollars |
| Teleport home | Go home |
| Sit on ground / stand up | Sit where you stand, or stand up |
| Stand up | Stand up from a seat |
| Fly / land (F) | Take off or land |
| Fly override | Fly where flying is forbidden |
| Movelock | Hold your position when you stop |
| Movelock options | How Movelock holds you |
| Quickjump | Jump and land without the animation delay |
| Movement enhancements (experimental) | Running, flight, obstacles, water and swimming settings |
| Enable swimming | Swim in water |
| Walk / run on water | Stay on the water's surface |
| AO | The Animation Overrider |
| Mini AO | The small AO panel |
| Pose stand | Hold a stand pose to adjust attachments |
| Stop animations | Stop the animations playing on you |
| Resync animations | Restart the animations around you together |
| Avatar alignment | Turn your avatar to an exact heading |
| Face nearest avatar | Turn toward the closest resident |
| Movement controls | On-screen movement buttons |

### Camera and view

| Button | What it does |
|---|---|
| Camera controls | On-screen camera buttons |
| Mouselook (M) | First-person view |
| VR view | View the world in a VR headset (experimental) |
| Immersive mode | Hide everything but the chat |
| Hide the interface | Hide every window and bar |
| Hide HUDs | Hide the HUDs you wear |
| Hide name tags | Hide the names over avatars |
| Show friends only | Hide every avatar but your friends |

### Communication

| Button | What it does |
|---|---|
| Conversations | Nearby chat, IMs and group chats |
| Chat bar | Show or hide the nearby chat input |
| Speak | Turn your microphone on or off; its panel sets push-to-talk or toggle |
| Nearby voice | Who is in voice and who speaks |
| People | Friends, nearby people, groups, contact sets and blocked residents |
| Friends | The People window on your friends |
| Radar | The People window on the residents around you |
| Contact sets | The People window on your contact sets |
| Block list | The People window on blocked residents |
| Group titles | Every group title, and the one worn by region |
| Conversation log | Every conversation of the account |
| Gestures | The gesture manager |
| Omnifilter | Rules that hide, rewrite or answer messages |

### Places and land

| Button | What it does |
|---|---|
| Search | Residents, places, events, groups and classifieds |
| Places | Favourites, landmarks and history |
| Favorites | Your favourite places as a menu |
| Destinations | The grid's Destination Guide |
| Teleport history | Places you teleported to |
| Create landmark | A landmark of this place |
| World map | The map of the grid |
| Mini-map | The map of the region |
| Region tracker | Regions you watch |
| SLurl address bar | A field with the address of your location |
| About Land | The parcel you stand on |
| Region / Estate | The region and estate |
| Area search | Objects rezzed around you |
| Grid status | The grid's incidents and maintenance |

### Inventory

| Button | What it does |
|---|---|
| Inventory | Your inventory |
| Dual-panel inventory | A second inventory panel beside the first |
| Library | The quick library (Ctrl+Space) |
| Marketplace listings | Your Marketplace listings |

### Building

| Button | What it does |
|---|---|
| Build | The build tools |
| Build - Camera | The build tools on Focus camera |
| Build - Move | The build tools on Move objects |
| Build - Edit | The build tools on Edit objects |
| Build - Create | The build tools on Create prims |
| Build - Land | The build tools on Edit land |
| Edit particles | The particle editor on your selection |
| Beacons | Markers on scripted, physical, sound and particle sources |
| IK Edit | The IK posing workbench |
| Poser | The photo poser |
| LiveMesh | Live preview of your Blender or Maya mesh |

### Import

| Button | What it does |
|---|---|
| Import | The quick import bar |
| Import textures | Upload textures picked on your disk |
| Import sounds | Upload sounds |
| Import animations | Upload animations |
| Import materials | Upload PBR materials |
| Import meshes | Upload meshes |
| Local files | Show textures from your disk in the world without uploading |
| Advanced import | The full import window |
| Import settings | How uploads behave |

### Photos and video

| Button | What it does |
|---|---|
| Photo | The photo mode |
| Save photo to disk | A photo with the last settings, straight to your disk |
| 360° photo | A panorama around the camera |
| Photo roll | The session's last photos |
| Phototools | Photographers' settings in one window |
| Director | Film a camera track |
| Second camera | A window that keeps showing your avatar |

### World tools

| Button | What it does |
|---|---|
| Environments | Pick a sky, water or day cycle for yourself |
| Sound explorer | Sounds around you and their sources |
| Asset blacklist | Derendered objects and residents |
| Web browser | The built-in web browser |

### Settings and tools

| Button | What it does |
|---|---|
| Preferences | The Preferences window |
| Quick preferences | The settings worth a button |
| Graphics preferences | Preferences on its Graphics page |
| Debug settings | Every setting by its internal name |
| Performance | The resource monitor |
| Statistics | The resource monitor |
| Gaming mode | Stop drawing the world and slow the viewer down for a game, staying logged in |
| Report abuse | Report a resident, object or place |
| Report a bug | The bug form |

### Not available yet

Flickr, Primfeed and Discord (sharing to those services) and Phototools
camera can be placed on a bar but do nothing in this version.

## Right-click menus

Right-click something in the world. Entries you may not use are greyed.

### Your avatar

- **Sit / Stand up**, **Fly / Land**: sit on the ground or stand; take off
  or land.
- **Remove** ▸ **Clothing**, **HUDs**, **Detach**: take off one worn item;
  **Detach all**: every attachment at once.
- **Appearance** ▸
  - **Current outfit**: the items you wear.
  - **Change outfit**: the Appearance window on your outfits.
  - **Edit shape**: the shape editor
    ([Shape editor](../README.md#shape-editor)).
  - **Export my appearance XML…**: saves your shape and appearance values to
    a file ([Export your appearance XML](../README.md#export-your-appearance-xml)).
  - **Edit outfit**: add or remove items of the current outfit.
  - **Hover Height**: raises or lowers your avatar from -3 to +3 m
    ([Hover height](../README.md#hover-height)).
  - **Reset mesh LOD**: reloads the detail levels of the meshes you wear.
  - **Force appearance update (rebake)**: rebuilds how others see you.
- **Community** ▸ **Friends**, **Groups**, **Profile**, and **Display
  name…** to change the name others see.
- **Reset camera**: the camera back behind you.
- **Script information**: the scripts you wear and the memory and time they
  use.
- **Show textures**: the textures of what you wear. **Refresh textures**:
  downloads them again.
- **Reload avatar**: rebuilds your avatar on your screen.
- **Reset skeleton**, **Reset skeleton and animations**: bones back to
  their default positions.
- **Particles** ▸ blocks the particles of an object or of its owner.

### Another resident

- **View profile**, **Add friend**, **Send IM**, **Give calling card**,
  **Voice call**, **Invite to group**, **Offer teleport**.
- **Add to contact set**: puts them in one of your contact sets, or a new
  one.
- **Go to**: walks you to them. **Follow** / **Stop following**: keeps
  following them, even when they run or fly.
- **Look toward avatar**: turns your camera on them. **Zoom**: brings the
  camera close.
- **Pay**: gives them L$.
- **Inspect avatar**: lists what they wear and who made it. **Avatar
  information**: their render cost and details. **Show textures**,
  **Refresh textures**: their textures.
- **Reset** ▸ **Reset mesh LOD**, **Reset skeleton**, **Reset skeleton and
  animations** on your screen; **Reload avatar** rebuilds them.
- **Disturbance** ▸
  - **Report**: report abuse about them.
  - **Block**: block their chat, IMs and objects. **Block voice**: mute only
    their voice.
  - **Derender temporarily**: stop drawing them until you leave.
    **Derender & blacklist**: stop drawing them for good (undo it in the
    Asset blacklist).
  - **Block particles**: hide their particles.
  - **Block worn sounds**, **Block rezzed object sounds**, **Block gesture
    sounds**: silence their sounds of that kind.
- **Moderation** ▸ with land or estate rights: **Freeze**, **Eject from
  parcel**, **Send home**, **Kick from estate**, **Ban from estate**; with
  voice moderation: **Mute in nearby voice for everyone**, **Mute everyone
  in nearby voice**, **Unmute everyone in nearby voice**.
- **Admin** ▸ grid administrators: **Kick from the grid…**, **Freeze…**,
  **Unfreeze…**.

On one of their attachments the menu adds **Clicked object** ▸ **Object
profile**, **Inspect**, **Script information**, **Object information** and
**Refresh textures** for that attachment.

### An object

- **Touch**: clicks the object (its own touch text may replace the name).
  **Sit here** / **Stand up**. **Open**: shows its contents to copy.
- **Pay**, **Buy**: pay the object or buy it, its copy or its contents.
- **Edit**: the build tools on it. **Edit PBR material**: its material.
  **Build**: the build tools.
- **Take**: into your inventory. **Take copy**: a copy, leaving it in place.
  **Take multiple** ▸ several selected objects as one combined item or as
  separate items, taken or copied.
- **Wear**, **Add**, **Attach to** ▸ a body point, **Attach to HUD** ▸ a
  screen point.
- **Return**: sends it back to its owner (with land rights). **Delete**:
  to your trash.
- **Object** ▸
  - **Profile**: the object's name, owner, creator and description.
  - **Inspect**: the objects of the linkset and their creators.
  - **Script information**: its scripts and the memory and time they use.
  - **Object information**: its figures (prims, land impact, physics…).
  - **Link**, **Unlink**, **Edit linked parts**: build a linkset or edit
    one part.
  - **Save back to object contents**: put it back in the object it came
    from.
  - **Reset scripts**, **Run scripts**, **Stop scripts**, **Remove
    scripts**: on every script of the selection.
  - **Show in inventory**: the inventory item it was rezzed from.
  - **Show in region objects**, **Show in characters**: find it in the
    estate's lists.
  - **Save as** ▸ **Collada** or **OBJ**: exports the object to a 3D
    file for other tools, when your permissions allow it. **Backup** is
    not available yet.
- **Zoom**: brings the camera close.
- **Disturbance** ▸ **Report**, **Block**, **Derender temporarily**,
  **Derender & blacklist**, and blocking its sounds.
- **Refresh textures**: downloads its textures again.
- **Reset skeleton**: for animesh.
- **Particles** ▸ **Block this object's particles**, **Block the owner's
  particles**.

### Your attachments and HUDs

- **Edit**, **Edit PBR material**: edit what you wear.
- **Detach**: back to your inventory. **Detach and Delete**: to your trash.
  **Drop**: onto the ground.
- **Sit / stand**, **Fly / land**, **Stop animations**.
- **Show in inventory**. **Add to favorites** / **Remove from favorites**:
  your favourite wearables.
- **Object profile**, **Inspect**, **Script information**, **Object
  information**.
- **Show textures**, **Refresh textures**.
- **Disturbance** ▸ **Derender temporarily**.
- On a HUD: **Lock quick movement** keeps Ctrl + drag from moving it;
  **Local size** shows the size it has on your screen; **Reset to 100%**
  and **Forget saved size** undo a resize ([HUDs](../README.md#huds)).

### The ground

- **About Land**: the parcel you clicked.
- **Sit here**, **Stand up**.
- **Zoom**: the camera on that spot.
- **Buy land**, **Buy access**: when the parcel is for sale or sells passes.
- **Build**: the build tools, to rez there. **Edit land**: terraform or
  select the parcel.
- **Show boundaries**: the parcel's lines.

### LiveMesh objects

Objects shown by [LiveMesh](BLENDER_LIVE.md) exist on your screen only:
**Edit**, **Edit linked parts**, **Inspect**, **Zoom**, **Wear** / **Attach
to**, **Delete**; worn ones offer **Detach** and **Drop to ground**.

## Preferences

The pages of the Preferences window, in sidebar order, with what each
section controls. Each setting also explains itself in its tooltip.

### Aurora

- **Redrawn windows**: for each redesigned window (Conversations, nearby
  chat, world map, Places, Destinations, People, profiles, photo window,
  search, Region / Estate, inventory, outfit gallery, build tools, Pay,
  money tracker, camera and movement controls), the Aurora layout or the
  Legacy one.
- **In the world**: name tags as plates or classic text, look-at targets,
  selection beams, the rez effect, hover tips, coloured sky ambient and
  volumetric or flat clouds.
- **Interface**: the animated notification bell or Legacy toasts, glass
  islands or classic bars, the restart alert as a card or a yellow box.
- **Building**: the hologram shown while you move an object.
- **Aurora bridge**: the small scripted attachment Aurora makes and wears
  for Movelock, avatar heights in the radar, script and object information
  and pose requests. Turned off, those features are unavailable.
- **Gaze**: whether your avatar looks at the point under the cursor or in a
  direction.
- **Movement**: your avatar's own movement shown at once, or as the server
  sends it.
- **Animations**: animation timing on a synchronized clock or the Legacy
  way.

### Graphics

- **Environment**: time of day, environment fade, the night sky (real stars
  or Legacy), sun and moon rays, planet curvature, far terrain and whether
  to keep the environment.
- **Ray tracing**: ray-traced sun and local light shadows, their softness,
  indirect light, global illumination probes and reflections, at a quality
  you choose (cards with ray tracing).
- **Graphics card**: which card to use on a PC with two.
- **Overlays**: whether other programs' overlays may draw over Aurora.
- **Frame rate**: match the display, 3D render scale, vertical sync,
  fullscreen, the frame rate limit (also when unfocused), pausing the render
  when the card is overloaded.
- **Parcel filtering**, **Parcels where the filter applies**,
  **Always-visible parcels**: hide what stands outside the current parcel,
  everywhere or on listed parcels, with exceptions.
- **Environments saved for parcels**: the skies you saved for particular
  parcels.
- **Presets**: the graphics level and your saved graphics profiles.
- **Distance and detail**: PBR rendering, draw distance and its progressive
  growth, object fade, trees, particles, occlusion, texture memory,
  anisotropic filtering, maximum texture resolution and adaptive loading.
- **Mesh optimization**: repair poor levels of detail and lighten dense
  meshes seen from far.
- **Avatars**: how many avatars render fully, maximum complexity and worn
  surface, how loading avatars look, who the limit applies to, avatar
  physics.
- **Photo**: photo quality, and turning it off after a crash.
- **Local lights**: how many nearby lights, and other avatars' face lights.
- **Shadows**: shadow quality, projector shadows, contact shadows, soft
  shadows and their intensity.
- **Ambient occlusion**: SSAO or GTAO, its quality and indirect light.
- **Exposure and glow**: exposure, glow and bloom.
- **Reflections**: water reflections, mirrors, screen-space reflections and
  reflection probes (what shiny surfaces reflect, how many, how far).
- **Aurora water**: the enhanced water effects (waves, foam, wet shores,
  ripples, caustics, spray, bubbles, wet avatars) and their quality.
- **Anti-aliasing**: the anti-aliasing method, FSR upscaling and specular
  anti-aliasing.
- **Transparency**: how transparent surfaces are ordered (standard, exact,
  stochastic).
- **Frame generation**: FSR frame generation or MetalFX frame
  interpolation.
- **Color and sharpness**: HDR and emissive, tone mapping and sharpness.
- **Motion blur**: on or off, and its strength.
- **World filters**: filters applied to the whole view.
- **Depth of field**: on or off, where it focuses, aperture, focal length,
  blur and quality.

### Camera

- **Viewpoint**: the camera preset, its position and focus point, its
  angles.
- **Camera movement**: viewing angle, distance behind the avatar,
  transitions, smoothing and the flying camera lag.
- **VR**: set up VR at startup.
- **Behavior**: whether the camera returns when you move or teleport, what
  Esc does, following the targeted object, the hover height or a body part,
  and the mouse wheel zoom.
- **Limits**: an unrestricted camera, and no camera collisions.
- **Mouselook**: entering and leaving mouselook, showing your avatar and the
  interface in it, the Alt + right-click menu, combat aids and target
  markers.
- **Crosshair**: its shape (dot, cross, circle, Legacy or your own image),
  size, thickness, gap, colour and outline.

### VR

VR mouselook, gamma, colour vibrancy and resolution per eye for the headset
([VR](VR.md)).

### Avatars

- **Avatar name tags**: whose tags show (yours, friends', others'), for how
  long, from how far, contact set markers, complexity and distance in the
  tags.
- **Avatar plates**: expanding plates on hover, full plates for friends,
  and what a click on a plate does.
- **Name colors**: names coloured by relation (you, friends, blocked).
- **Names**: display names or usernames, their format, name change
  announcements, hiding "Resident", group titles.
- **Typing**: "is typing" in the name tags.
- **Look-at targets of others**: show where others look, with names and
  lines.
- **Head follows the mouse**: how far your head turns toward the pointer,
  and random eye movements.
- **Feet**: Aurora's foot placement on the ground, also while moving.
- **Ground sit**: fit a ground sit to the ground and your shape.
- **Typing and voice**: the typing and chat animations, lip sync when
  speaking.
- **Appearance editing**: the camera while you edit, the A-pose, the Bento
  idle animation fix.

### Build

- **New objects**: size, material, physical, temporary and phantom for new
  prims.
- **Look of new objects**: colour, transparency, glow, fullbright and
  shininess for new prims.
- **Create tool**: keep creating after the first prim, open and close Build
  with it.
- **Uploads**: upload with the floating import bar.
- **Selection**: what you may select, highlight, selection beams and the
  selection distance.
- **Editing**: the material tab, edit axis, stretching, following the
  object, wheel editing, rezzing under the land group, handle size and drag
  distance.
- **Ruler settings**: unit, intersections, angle, precision, ticks and
  opacity of the ruler.
- **Clicks on objects**: what Shift, Ctrl and double clicks do in the build
  tools.
- **Script editor**: font size, wrapping, tabs, search placement,
  llOwnerSay to script debug, recompilation.
- **LSL preprocessor**: the optimizer, `switch()`, lazy lists and
  `#include` from disk.
- **External editor**: your own editor command and its live sync.
- **Script messages**: where script messages go.

### Chat

- **Nearby chat**: text size, time stamps, usernames, emoji, how messages
  look, blocked residents' chat, chat bar behaviour, name and gesture
  completion, @ mentions, chat lines above the bar and bubbles above
  avatars.
- **Conversations**: time stamps, the Contacts tab, separate windows, typing
  notices, flashing, unread markers, IM counts in the title and the
  conversation thumbnails.
- **Groups and blocking**: rejecting group chats, group notices in chat,
  snoozing, conferences, block list announcements.
- **Script errors**: show your scripts' errors in nearby chat, or say them on
  a channel.
- **Link previews**: which links preview by themselves, where, at what size,
  and your own image sites.
- **Videos**: where short videos play, their volume and subtitles.
- **GIFs**: the GIF button, its content filter and your API key.
- **Toasts**: friends online / offline, payment and sale notices, offers
  and region messages in the middle of the screen, toast durations.
- **Script dialogs**: how many dialogs one object may show.
- **Taskbar and system notifications**: flash the taskbar and show system
  notifications.
- **Keyword alerts**: words that highlight a message or play a sound.
- **Recording**: the conversation log and saving chat history.
- **Folder**: where the history is kept, deleting it, importing it from
  another viewer.
- **Away**: when you go away, sit and quit by yourself.
- **Auto-replies**: the texts the auto-reply modes send.
- **Automatic declines**: exceptions to the decline modes.
- **Spell checking**: the dictionaries.
- **Auto-replace**: words replaced as you type, in lists.

### Sound and voice

- **Devices**: the speakers, voice output and microphone.
- **Volumes**: the volume of each kind of sound, with perceptual sliders.
- **Music and sounds**: parcel music, fading, the music title, collision
  and gesture sounds, where you hear from, Doppler, muffled sounds behind
  walls, HRTF for headphones, reverb, muting when minimized.
- **Interface sounds**: the sounds of the interface, IMs, group messages
  and conferences.
- **Voice**: voice on or off, where you listen from, the microphone button,
  push-to-talk, microphone gain and test.
- **Calls**: declining group calls, conferences or private calls.
- **Microphone processing**: automatic gain, echo cancellation, noise
  suppression.
- **Voice indicators**: the speaking glow, the voice dot over avatars and
  lip sync.

### Media

- **Playback**: parcel and shared media, auto-play, whose media start by
  themselves, HUD media, how many players at once.
- **Filter**: which media sites may play.
- **Plugins**: the media plugins and their download.

### Privacy

- **Visibility**: appearing in search, who knows you are online, offline
  IMs by e-mail.
- **Calls and messages**: only friends and groups may call or IM you,
  objects' messages from elsewhere.
- **My look-at target**: what others see of where you look.
- **Photos**: quiet photos.
- **Scripts and content**: the language scripts see, the maturity rating
  you accept.
- **Crash reports**: whether crash reports are sent.
- **Your data**: the privacy policy.

### Protections

- **Large surfaces**: hide objects with a huge surface.
- **Anti-spam**: flood protection on chat, IMs, sounds and offers.
- **Web links**: warn before opening external links, and your trusted
  sites.

### RLVa

Turns [RLVa](RLVA.md) on or off and sets how scripted restrictions behave:
redirected chat, attachment locks, experiences, shared folders, logs and
the list of active restrictions.

### Layout

- **Bars**: bar scale, the bug button, the Stand / Stop flying button, the
  place bar, favourites, the traffic indicator, the balance and the clock.
- **Windows**: window scale, snapping, screen edges, reset of window
  positions, the right-click menu as a list or a pie, the loading backdrop.
- **Hover tips**: when, where and how the tips show.
- **At startup**: windows opened at login.
- **Floating text**: fading, highlighting and the background of the text
  over objects.
- **Window title bars**: the buttons in every window's title bar.

### Appearance

- **Skin**: high contrast and your own skin folder.
- **Opacity**: of windows, bars, chat lines, the mini-map, menus and name
  tags.
- **Interface colors**: accent, window background and text colours.
- **Font**: the interface font and text size.
- **Messages**, **Mini-map markers**, **Emitter**, **Chat mentions**,
  **Every color**: the colours of chat, the mini-map and the rest of the
  interface.

### Accessibility

- **Vision**: high contrast, no glass.
- **Scrolling**: wider, more visible scroll bars and how they behave.
- **Interface colors**, **Reading**, **Hearing**: the colour, text size and
  sound settings that help, gathered from the other pages.
- **Color blindness**: a correction for your colour vision.
- **Motion**: reduce animations.
- **Cursor**, **Touch cursor**: their size and look.

### Confirmations

- **Before acting**: the confirmations before teleporting, closing all IMs,
  trashing items, leaving worn items behind, returning objects, dropping
  attachments, script actions and paying.
- **Marketplace listings**: the confirmations for listing changes.
- **Alerts of the region**: server version changes, returned objects,
  script count changes, the restart alert.
- **Bumps, pushes & hits**: collisions reported in chat or to scripts.
- **Asked by other pages**: confirmations set elsewhere.
- **Warnings and notices**: other warnings you can turn off.

### Inventory

- **Sorting**: the display order.
- **Display**: the library, tooltips, thumbnails on hover, folder colours,
  the Recent, Worn and Favorites tabs.
- **Double-click**: whether it adds objects and clothes.
- **Removing object contents**: warnings when taking items out of an
  object.
- **Before acting**: asking before moving items to the trash.
- **Also search in…**: the library, trash and outfit folders.
- **Received items**: accepting offered items, notices, Marketplace
  deliveries.

### Controls

- **Mouse**: sensitivity, inverted vertical axis, walking with both
  buttons, MMO-style buttons, the double click on the ground, clicks on
  seats.
- **Left click on rigged objects**: whether clicks reach animesh and
  rigged attachments.
- **Keyboard**: strafing, arrow and letter keys while chatting, WASD,
  walking backward, flying and landing with the arrows, Quickjump, flying
  after a teleport, and the shortcut editor.
- A second tab sets the joystick and 3D mouse: the device, flycam, motion
  smoothing and each axis' mapping and sensitivity.

### Controller

A gamepad's buttons and sticks in avatar mode, first person and flycam, and
the flycam's zoom.

### Game controls

The axes (offset, inversion, dead zone) and buttons of game controllers.

### Shortcuts

Every keyboard shortcut, searchable by action, category or key, and
changeable.

### Commands

The words of the [chat commands](#chat-commands), whether they are on, and a
channel their answers can also go to.

### System

- **Language**: the interface language, or your own language file.
- **Updates**: how updates are offered, stable or beta, and how often to
  check.
- **Second Life links**: open SLurl and Hypergrid links in Aurora.
- **Backup**: back up and restore your settings, import lists from another
  viewer.
- **Remove Aurora from this computer**: removes what Aurora registered
  outside its folders ([Removing Aurora](../README.md#removing-aurora)).

### Network and cache

- **Grids**: the grid manager.
- **Network**: maximum bandwidth and download connections.
- **Proxy**: HTTP and SOCKS 5 proxies.
- **Disk cache**: its size, folder and clearing.
- **Web browser**: which browser opens links, the home page, JavaScript.
- **Logs and tools**: the session log and the Dev Toolbox.

### Just for fun

Jiggly name plates, the click combo counter and the contactless Pay window.

## Chat commands

Typed in the nearby chat bar. Each word can be changed, or turned off, in
Preferences › Commands.

| Command | What it does |
|---|---|
| `calc <expression>` | Calculates the expression and shows the result |
| `rolld [dice] [faces]` | Rolls dice |
| `dd [+-]metres` | Sets the draw distance, or changes it by that much |
| `fps [+-]n`, `fps 0` | Sets or changes the frame rate limit; `0` removes it |
| `bw kbps` | Sets the maximum bandwidth |
| `gtp x y [z]` | Teleports to a position in the region |
| `flr [offset]` | Teleports down to the ground under you |
| `gth [+-]z` | Teleports to an altitude, or up or down by that much |
| `tp2cam` | Teleports to the camera |
| `tp2 name` | Teleports to a nearby resident, by part of their name |
| `tph` | Teleports home |
| `mapto region[\|x y z]` | Teleports to a region, at a position if given |
| `offertp uuid` | Offers a teleport to a resident |
| `trkpos <x, y, z>` or `trkpos name` | Tracks a position or a resident on the map |
| `/zoffset_up`, `/zoffset_down`, `/zoffset_reset`, `/zoffset [+-]z` | Changes the hover height |
| `/touch uuid`, `/siton uuid`, `/standup` | Touches an object, sits on it or stands up |
| `rezplat [width]` | Rezzes a flat platform under you |
| `key2name uuid` | Shows the name of a resident |
| `cpcampos`, `pstcampos` | Copies the camera position, or moves the camera to the copied one |
| `/media url type` | Sets and plays a parcel media URL |
| `/music url` | Sets and plays a music stream |
| `cao on`, `cao off` | Turns the AO on or off |
| `cao sit`, `cao sit on`, `cao sit off` | Toggles, keeps or replaces the AO's sit |
| `clrchat` | Clears the nearby chat |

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
