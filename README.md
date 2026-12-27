# capot-son

Close the lid and the sound goes to 0 %. Open it and your volume is back. For laptops on Linux that keep running with the lid closed. [Version française](README.fr.md)

KDE can turn off only the screen when the lid closes, so downloads and builds go on. The music goes on too, in your bag. This small program mutes it.

- It lowers the current output to 0 % and remembers the volume.
- On opening, it restores that volume, unless you changed it in between.
- Bluetooth headphones are left alone, unless you install it with `--bluetooth`.

It listens to UPower on D-Bus, with no timer. Written in Rust.

## Install

**Download:** [latest release](https://github.com/glime32/capot-son/releases/latest), built for Linux x86-64.

```sh
git clone https://github.com/glime32/capot-son
cd capot-son
sh installer.sh              # --bluetooth to include headphones, --retirer to remove it
```

It runs as a user service, without root. You need Rust and `pactl` (PipeWire or PulseAudio). `capot-son fermer` and `capot-son ouvrir` do by hand what closing and opening the lid does.
