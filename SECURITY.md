# Reporting a security fault

**Most of it belongs in the open.** Use an [ordinary issue](https://github.com/coraxloop/superloop-lint/issues) for most faults. A private report gives people time to protect themselves before the details become public.

**Write privately if both are true:**

1. **A stranger gets power over an installation that is not theirs.** They can run commands or change files there, or they hold one of its passwords, sign-ins or secret keys. An installation is the computers and accounts on which somebody runs the linter. A stranger starts with nothing there: no login, no running program, no server.
2. **You saw it happen** with a version we released, used as its guide says. Working it out from the code is not enough. Try things only on your own computers and accounts.

Here the stranger is usually whoever wrote something the linter reads: a project you cloned, a change sent to yours or a registry you import.

For example, a project you cloned makes the linter:

- change a file outside the project when you format it
- run a program the project brought along
- print a key from outside the project into a log others can read

Changing a file inside the project also counts as power if another program runs it automatically, as Git does with a hook.

**Report other faults in the open.** Examples include a wrong verdict, a crash, a run that never ends, ordinary file damage inside the project or a message quoting the project's own text. Replace confidential text before posting. A weakness you found in the code but never saw happen belongs in an ordinary issue.

**Not sure?** Ask yourself: if this were posted today, could a stranger use it against somebody else's installation before its operator can install a fix? Unless your answer is a clear yes and you saw it happen, write in the open, without the steps to use it. We can still ask you for a private report.

**Never send a password, a key or other people's data,** not even privately. "It printed a key" is enough. Did it show one of yours? Change it now.

**How to send a private report.** Use this repository's Security tab and choose "Report a vulnerability". Give the version, what you did and what it opened. If you cannot find the button, open an issue that says only that. Already posted the fault? Add nothing there, and send the rest privately with the issue's number.

Have a fix? Keep it private, even in your own copy. Offer it in the report.

Heard nothing? Ask in an issue that says only that you are waiting.

**What happens then.** We read these reports on the days when we can, and promise no time. Nobody here can help within hours. If we close your report, we say why, and if it belongs in the open we ask you to post it there. If we ask you for something, we answer what you send. We pay no rewards. When a release with the fix is out, its changelog says what was wrong and what you should do. Please keep the details private until then. If you want to publish earlier, tell us the day first.
