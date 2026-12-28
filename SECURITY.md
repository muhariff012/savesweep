# Security Policy

SaveSweep never asks for or stores your Instagram password, cookies, or
token. You log in yourself in the Instagram app. On Android, SaveSweep
shows a small popup over Instagram (Start, Stop, settings, close) and uses
an Accessibility service only while Instagram is in front, only after you
press Start, and only on the Saved page. In other apps it only sees the
app name so the popup can hide. The app has no internet permission; its
only Android permission is displaying the popup over other apps, which you
grant yourself in Android settings and can revoke any time.

Automation still risks Instagram account restrictions. Preview mode, a
session limit, adjustable delays, and automatic stop on warnings reduce
that risk; they do not remove it.

If you find a security problem, please report it privately through
GitHub's private vulnerability reporting (Security tab) instead of a
public issue. Do not include passwords, cookies, tokens, or keystores in
any report.
