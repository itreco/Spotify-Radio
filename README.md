<div align="center">

# Spotify Radio

Play Spotify through the car radio in **Grand Theft Auto VI**.

[**Download SpotifyRadio.asi**](https://github.com/itreco/Spotify-Radio/releases/latest/download/SpotifyRadio.asi) &nbsp; · &nbsp; [Releases](https://github.com/itreco/Spotify-Radio/releases)

</div>

---

Select **Spotify** on the radio wheel to resume your queue. The wheel shows the track, artists and available album art. Step out of a running car and the music fades as you walk away.

### Install

1. Close the game. Remove any older Spotify radio plugin, including `CarRadio.asi`, and close its helper.
2. Copy `SpotifyRadio.asi` into the `mods` folder beside `vodka.exe`.
3. Sign in to Spotify desktop on this PC, launch the game and select **Spotify**.

**One file.** No VISE, ViceHook or separate radio helper required.

Windows 11 x64 · VODKA with native mods enabled · GTA VI build 1.0.2.1

### Controls

| Action | Keyboard | Xbox | PlayStation |
| --- | --- | --- | --- |
| Previous track | Ctrl + ← | D-pad left + X | D-pad left + □ |
| Next track | Ctrl + → | D-pad left + B | D-pad left + ○ |
| Volume | Ctrl + ↑ / ↓ | | |

<details>
<summary>Playback and volume</summary>

The station starts at 100% with a +3 dB boost. To disable the boost, put `volume_db = 0` in an optional `CarRadio.toml` beside the plugin and restart the game.

If the station is silent, choose this PC as the playback device and start a song once in Spotify. Return focus to the game.

The plugin lowers Spotify in the Windows volume mixer while routing audio through the game. Switch the radio off and wait a couple of seconds before quitting. If Spotify stays quiet after a crash, restore its level in the Windows volume mixer.

</details>

<details>
<summary>Build from source</summary>

Use the pinned Rust toolchain, MSVC and Windows SDK. Run `cargo build --release --locked` and rename `target/release/car_radio.dll` to `SpotifyRadio.asi`.

</details>

---

**Adapted by Reco** from [c4k3ss's GTA VI Spotify Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio/tree/61b8dfe527c50dec7d256112fc898099414d9a6d) · [MIT license](LICENSE)

This fork adds keyboard controls, station volume, automatic Spotify launch and pause handling. The updater and separate recovery process are omitted.

<sub>Unofficial fan project. Not affiliated with Spotify or Rockstar Games.</sub>
