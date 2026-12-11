[Français](README.md) · [English](README.en.md)

# LocalDock

Lanceur **local-only** pour tes serveurs de dev en loopback.  
**Gratuit** · **100 % local-first** · **Mr-Aurevo-X** · mises à jour **non garanties**

[Télécharger l’installeur](https://github.com/Mr-Aurevo-X/LocalDock/releases/latest) — `LocalDock_0.1.4_x64-setup.exe` (ou zip portable `LocalDock.zip`) · **v0.1.4**  
[Toutes les releases](https://github.com/Mr-Aurevo-X/LocalDock/releases)

**Linux :** passe par **[Hub Dev](https://github.com/Mr-Aurevo-X/Hub-Dev-Linux)** — pas par LocalDock.

## Aperçu

- **Accueil** — nombre de ports ouverts, apps enregistrées à la main, racines de confiance + **Parcourir** / scan
- **Ports ouverts** — nom du process, chemin, ligne de commande, ouvert depuis…
- **Historique** — journal local sur **ce PC**
- FR | EN dans l’app · chrome Void Glow (`min` / `max` / `close`)

## Pourquoi LocalDock

- Gratuit (usage non commercial, `LICENSE`) — pas de compte, pas d’abonnement
- Local-first — **pas de télémétrie éditeur**, **pas de portail HTTP**
- LocalDock n’écoute **aucun** port ; tes apps enfants sont orientées vers `127.0.0.1`
- Seule connexion hors machine : vérif. version GitHub **si tu la laisses activée** dans À propos (lecture seule, pas de téléchargement)
- Le registre (`apps.json`) est **propre à ce PC et à ce compte Windows** — les chemins ne suivent pas une install ailleurs

## Sur ton PC

| Quoi | Où |
|------|-----|
| **App** | Installeur `LocalDock_<version>_x64-setup.exe` (par utilisateur, sans admin) ou zip portable |
| Registre | `%APPDATA%\LocalDock\apps.json` |
| Historique | `%APPDATA%\LocalDock\history.json` |
| Préférences | `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` (partagé entre apps) |

## Installer

1. Télécharge `LocalDock_<version>_x64-setup.exe` sur la [dernière release](https://github.com/Mr-Aurevo-X/LocalDock/releases/latest) et lance-le : installation par utilisateur (sans droits admin), raccourci menu Démarrer, désinstallation via Paramètres → Applications  
2. Mise à jour : relance le nouveau setup (ton registre d’apps reste dans `%APPDATA%\LocalDock\`)

**Portable** : [`LocalDock.zip`](https://github.com/Mr-Aurevo-X/LocalDock/releases/latest/download/LocalDock.zip), extrais où tu veux et lance `Lancer.cmd` (ou `localdock.exe`).

Windows peut afficher un avertissement : les binaires ne sont **pas signés**. C’est **SmartScreen**, pas un antivirus qui dit « virus ».

## Version officielle uniquement

La seule version que je cautionne :

**https://github.com/Mr-Aurevo-X/LocalDock**

Un fork ou une copie modifiée ailleurs **n’est pas** ma version — je n’en suis pas responsable.  
Logiciel **tel quel**, sans garantie — détails dans `LICENSE` et `PRIVACY.md`.

## Légal

- **100 % gratuit** (usage non commercial, PolyForm Noncommercial 1.0.0)
- **Local-first** — pas de télémétrie éditeur
- **Mise à jour non garantie** — vérif. GitHub optionnelle, pas d’install auto
- **Copyright © 2026 Mr-Aurevo-X**

À propos dans l’app : CGU, confidentialité, mentions, licences, chemins locaux.

## Soutien (optionnel)

Si le boulot te plaît, un café — sinon profite.

[![Discord](https://img.shields.io/badge/Discord-Mr--Aurevo--X-5865F2?style=for-the-badge&logo=discord&logoColor=white&labelColor=050807)](https://discord.com/users/406891052516114442)
[![Crypto](https://img.shields.io/badge/Crypto-dons_·_tips-f7931a?style=for-the-badge&logo=bitcoin&logoColor=050807&labelColor=050807)](https://github.com/Mr-Aurevo-X#user-content-support)

---

Rêvée par **Mr-Aurevo-X**. Cursor a réalisé le rêve.
