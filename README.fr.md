# capot-son

On ferme le capot, le son passe à 0 %. On l'ouvre, le volume revient. Pour les portables sous Linux qui continuent de tourner capot fermé. [English version](README.md)

KDE sait n'éteindre que l'écran quand le capot se ferme, donc les téléchargements et les compilations continuent. La musique aussi, dans le sac. Ce petit programme la coupe.

- Il met la sortie son actuelle à 0 % et retient le volume.
- À l'ouverture, il remet ce volume, sauf s'il a été changé entre-temps.
- Un casque Bluetooth n'est pas touché, sauf si on l'installe avec `--bluetooth`.

Il écoute UPower sur D-Bus, sans minuterie. Écrit en Rust.

## Installer

**Télécharger :** [dernière version](https://github.com/glime32/capot-son/releases/latest), déjà compilé pour Linux x86-64.

```sh
git clone https://github.com/glime32/capot-son
cd capot-son
sh installer.sh              # --bluetooth pour le casque aussi, --retirer pour l'enlever
```

Il tourne en service utilisateur, sans root. Il faut Rust et `pactl` (PipeWire ou PulseAudio). `capot-son fermer` et `capot-son ouvrir` font à la main ce que font la fermeture et l'ouverture du capot.
