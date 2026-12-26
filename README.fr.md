# TombPad · Shadow of the Tomb Raider

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · **Français** · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Télécharger pour Windows · TombPad-Windows.zip](https://github.com/scvnkl/shadow-of-the-tomb-raider-dualsense/releases/latest/download/TombPad-Windows.zip)**

TombPad prend en charge la DualSense sous Windows avec les icônes PlayStation, les vibrations et les gâchettes adaptatives. Il lit directement la DualSense et présente au jeu une DualShock 4 virtuelle. Le lancement automatique passe par **Epic Games**. Le dossier du jeu reste intact.

## Premier lancement

1. Téléchargez **TombPad-Windows.zip**, faites un clic droit dessus et choisissez **Extraire tout**. Gardez la DLL fournie à côté de TombPad.exe.
2. Connectez la DualSense en Bluetooth ou en USB. Fermez les autres logiciels de configuration de manette comme DS4Windows ou DSX.
3. Double-cliquez sur **TombPad.exe**. Il se connecte au jeu déjà ouvert ou le lance via Epic. Gardez la fenêtre ouverte. Pour une autre boutique, lancez le jeu en premier ou utilisez `--wait` puis démarrez le jeu manuellement.

**Au premier lancement.** Toutes les commandes nécessitent le pilote [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0). S’il est déjà installé, passez cette étape. En cas d’échec, TombPad propose d’ouvrir la page officielle. Le pilote n’est plus maintenu et son installation nécessite des droits d’administrateur. Si vous le souhaitez, téléchargez le programme d’installation sous **Assets**, installez-le, redémarrez si demandé et relancez TombPad. Le pilote n’est ni fourni ni installé automatiquement.

## Gâchettes adaptatives

Maintenez **L2** pour viser. Relâchez **L1** et utilisez la croix directionnelle pour choisir le profil de R2.

| ↑ Arc | ↓ Pistolet | ← Fusil à pompe | → Fusil d’assaut |
| --- | --- | --- | --- |
| Tension progressive | Course courte | Forte résistance | Pulsations |

La navigation dans les menus peut aussi changer le profil. De retour en jeu, appuyez à nouveau dans la direction voulue. Les effets dépendent de vos gestes. TombPad ignore les munitions, les impacts et l’arme équipée.

## Aide et désinstallation

- En cas de commandes en double, fermez les autres logiciels de manette et désactivez Steam Input pour ce jeu si nécessaire. Si le jeu reconnaît déjà la manette en USB, essayez le mode **effets seuls** sans ViGEmBus.
- Ouvrez le terminal dans le dossier extrait et exécutez `.\TombPad.exe --menu`. Choisissez **2** pour attendre le jeu, **3** pour tester les gâchettes, **4** pour jouer sans résistance, **5** pour les effets seuls ou **6** pour réinitialiser les gâchettes.
- Pour désinstaller TombPad, quittez avec **Ctrl+C** et supprimez son dossier. Ne désinstallez ViGEmBus dans les paramètres Windows que si aucune autre application ne l’utilise.

Utilitaire Windows non officiel et non signé. Testé en Bluetooth avec une DualSense standard, ViGEmBus 1.17.333.0 et Epic Definitive Edition 492.0_64. Les autres boutiques et la connexion USB restent à tester. Aucun fichier du jeu n’est inclus.

[Compiler à partir des sources (en anglais)](README.md#build-from-source)
