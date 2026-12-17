# 2. Git and its configuration
### Git:
**Git** is a distributed version control system that saves the history of file changes and helps teams work on a project.

On its own, Git cannot store data or share it with other users; it needs a server where it will save code changes.

You can create one yourself, or use services like GitHub, GitLab, GitVerse, and others.

### Some tips on Git commands:
1. Initialize Git in the folder: ``git init``.
2. Install the repository in the folder: ``git remote add origin REPOSITORY LINK``. (but you can also simply compile the repository from the site into a folder: ``git clone REPOSITORY LINK.``).
3. Collect all changes to the commit queue: ``git add.`` (or ``git add FILE NAME(s)``)
4. Commit the changes: ``git commit -m "WHAT IS CHANGED IN THIS VERSION"``
5. Send the commit to the server: for the first time: ``git push origin main``, subsequent times you can use ``git push``.
6. Undo the changes: ``git restore .`` - **rolls back all changes that were on the local disk and restores what was on the server; use with caution**, or ``git restore FILE_NAME`` to restore a file.
7. View the status: ``git status``
8. Remove untracked files: ``git clean`` - **Deletes all files that have not been committed by Git; use with caution**
9. Get files from the server: ``git pull``

This is not the entire list of commands; there are many of them, but these are the main ones you need for developing your program. You can view the full list of commands on the [Git website](https://git-scm.com/cheat-sheet).

## Happy working with Git!