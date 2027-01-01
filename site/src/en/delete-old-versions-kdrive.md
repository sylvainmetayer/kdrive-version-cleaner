---
layout: guide.njk
permalink: /en/delete-old-versions-kdrive/
autre: /supprimer-anciennes-versions-kdrive/
ordre: 1
title: "How to delete old file versions on Infomaniak kDrive"
h1: Delete old file versions on kDrive
court: Delete old versions
description: "Delete the version history on Infomaniak kDrive: file by file in the web interface, or by folder and by rule with kdvc, a free command-line tool."
chapo: "For a few files, the web interface is enough. For a whole folder or a rule, use kdvc."
maj: 2027-01-01
---
## In the web interface, file by file

1. Select the file, open the **⋮** menu, then **Version History**.
2. Delete a version from its own menu, or all of them with the button provided.

To see the versions of all your files, open **Manage kDrive**, then **Manage storage space**, and choose **File versions**. [Infomaniak's help](https://www.infomaniak.com/en/support/faq/2384/kdrive-view-version-history-and-restore-an-office-file-to-a-previous-version) describes these screens. It mentions neither a rule such as “keep the last 5” nor a cleanup by folder.

## By folder or by rule, with kdvc

[kdvc](/en/) is a free tool that runs in a terminal and goes through the Infomaniak API. Its interface is in French only, so the French labels are given below.

1. **Choose a target.** In the “Explorateur” (explorer) or “Top fichiers” (top files) tab, move to a file or a folder and press <kbd>c</kbd>. <kbd>C</kbd> takes everything on display.
2. **Choose a rule.** The arrow keys set the number of versions or days.
3. **Read the preview.** It lists each version concerned and the space freed. Nothing is deleted at this point.
4. **Type “oui” (yes).** Deletions go out one by one, and <kbd>Esc</kbd> stops them.

{% ecran "regle", "Cleanup rule window of kdvc on the Sauvegardes folder: keep the last 5 versions, delete those older than 90 days, or delete everything but the current version.", "Choosing the rule, on a sample folder.", "en" %}

## Which rule to choose

| Rule | When to use it |
|---|---|
| Keep the last N | Files changed every day: you can still go back a little. |
| Delete after X days | Finished projects, where only the recent state matters. |
| All but the current version | Files backed up elsewhere, when space is short. |
| Manual selection | One file, when you want to keep certain dates. |

The rule by number includes the current version: “keep the last 5” leaves the current file and four old versions. The rule by age looks at the date a version was created, not the date it was replaced: if a file unchanged for two years was overwritten by mistake yesterday, its good version is two years old and would be deleted.

## What kdvc never deletes

- The current version of your files. If the list received does not match the last scan exactly, the most recent version is kept as a precaution.
- Versions marked to be kept indefinitely in kDrive.
- A version protected between the preview and the deletion, if more than five minutes separate them: the list is read again just before.

## Can a deleted version be recovered?

No, treat it as final. kdvc keeps a log of what was deleted, which you can export as CSV, but not the content of the versions. If in doubt, download the version from the web interface first, or mark it to be kept indefinitely.

## Install kdvc

1. Download [the archive for your system](/en/#download) and extract it. On Windows, run `.\kdvc.exe` from the extracted folder. On macOS, first run `xattr -d com.apple.quarantine kdvc`, because the program is not signed with Apple.
2. Create a token on [the tokens page](https://manager.infomaniak.com/v3/ng/profile/user/token/list) of the Infomaniak manager, with the **drive** scope. Add **accounts** so that kdvc finds your account by itself. Keep it secret: it gives access to your files.
3. Give the token to kdvc in the `KDRIVE_TOKEN` environment variable, then start it.

On Linux and macOS, this keeps the token out of your shell history:

```sh
read -rs KDRIVE_TOKEN && export KDRIVE_TOKEN
./kdvc
```

On Windows, in PowerShell:

```powershell
$env:KDRIVE_TOKEN = Read-Host "Token"
.\kdvc.exe
```

kdvc only talks to the Infomaniak API. The token and the list of your files stay on your computer. The [full installation guide](/installer-kdvc/) is in French.

## How long it takes

The Infomaniak API accepts 60 requests per minute, and kdvc respects that limit. The preview takes one request per file and the deletion one per version: allow a little over a minute for 71 versions, and nearly 17 minutes for 1,000.
