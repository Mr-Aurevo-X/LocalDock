# Confidentialité — PC Command | Dev

Éditeur : Mr-Aurevo · Produit : PC Command | Dev

PC Command | Dev fonctionne sur votre PC. Pas de compte, pas d’analytics, pas de télémétrie, pas de
rapport de plantage. L’éditeur (Mr-Aurevo) n’exploite aucun serveur et ne reçoit aucune donnée
de l’app.

## 1. Connexions réseau faites par PC Command | Dev

PC Command | Dev n’écoute aucun port. Il ne fait qu’un seul type de connexion sortante :

| Quand | Hôte | Ce qui est envoyé |
|---|---|---|
| Au démarrage, et quand vous réactivez la vérification dans À propos, **seulement si** « Vérifier les nouvelles versions sur GitHub » est activé (activé par défaut) | `api.github.com` | Une requête HTTPS `GET /repos/MrAurevo/Hub-Dev/releases/latest`, faite avec le `curl.exe` fourni par Windows. GitHub voit votre adresse IP, un en-tête `User-Agent` indiquant PC Command \| Dev et sa version, et les en-têtes HTTPS standard. Rien sur vos projets, chemins ou réglages. La politique de confidentialité de GitHub s’applique. |

Désactivez la vérification dans À propos : PC Command | Dev ne fait alors plus aucune connexion sortante.

## 2. Liens que vous choisissez d’ouvrir

Ils s’ouvrent dans votre navigateur, seulement quand vous cliquez. Le site ouvert voit ce que
toute visite envoie (au minimum votre adresse IP), selon sa propre politique :

- `github.com` — dépôt et releases PC Command | Dev (À propos, bandeau de mise à jour) ;
- `discord.com` — bouton Discord facultatif ;
- `http://127.0.0.1:<port>` / `http://localhost:<port>` — vos propres serveurs de dev (« Ouvrir »).

La fenêtre des dons crypto copie seulement une adresse dans le presse-papiers. Rien n’est envoyé.

## 3. Ce que PC Command | Dev ne contrôle pas

- **Les apps que vous lancez.** Les serveurs de dev enregistrés sont des programmes normaux.
  PC Command | Dev les oriente vers `127.0.0.1`, mais leur trafic réseau (gestionnaires de paquets, API)
  leur appartient.
- **L’installeur.** Si Microsoft Edge WebView2 Runtime manque (rare sous Windows 10/11),
  l’installeur télécharge l’amorceur WebView2 chez Microsoft.
- **WebView2.** L’interface est affichée par Microsoft Edge WebView2, composant Windows régi par les
  conditions de Microsoft et vos réglages de diagnostic Windows.

## 4. Données stockées sur votre PC

| Chemin | Contenu |
|---|---|
| `%APPDATA%\LocalDock\apps.json` | Dossiers racines de confiance et apps enregistrées (nom, dossier, commande, arguments, port préféré) |
| `%APPDATA%\LocalDock\history.json` | Les 80 dernières actions locales (ajout de racine, scan, enregistrement, démarrage, arrêt, kill, retrait) avec l’heure et le nom, dossier ou port |
| `%APPDATA%\LocalDock\snippets.json` | Les extraits de texte enregistrés dans Outils (nom, étiquettes, texte), en clair ; créé au premier enregistrement |
| `%APPDATA%\LocalDock\apps.json.invalid-<heure>` | Seulement si un registre est refusé au démarrage : le fichier refusé, mis de côté |
| `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` | Langue et choix de vérification des versions, partagé avec les autres apps Mr-Aurevo |
| `%LOCALAPPDATA%\dev.localdock.app\` | Données du navigateur WebView2 (cache) créées par Windows pour l’interface |
| `%LOCALAPPDATA%\LocalDock\` | Le programme installé (version installeur) |

Les chemins du registre, de l’historique et des extraits sont aussi affichés dans À propos → « Chemins locaux ».

## 5. Tout effacer

1. Désinstallez PC Command | Dev depuis Paramètres Windows → Applications (ou supprimez le dossier portable).
2. Supprimez `%APPDATA%\LocalDock\` et `%LOCALAPPDATA%\dev.localdock.app\`.
3. Supprimez `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` si aucune autre app Mr-Aurevo ne l’utilise.

L’éditeur ne détient aucune donnée sur vous : il n’y a rien à demander ni à effacer de son côté.

## 6. Contact

Questions : ouvrez une issue sur <https://github.com/MrAurevo/Hub-Dev/issues>.
Failles de sécurité : voir `SECURITY.md` (signalement privé).
