**Linux: an AppImage and a Debian package**

Besides the archive, each release now has `Massif-X.Y.Z-x86_64.AppImage`, one file to make executable and run, and `massif_X.Y.Z_amd64.deb` for Debian and Ubuntu, which installs Massif in `/opt/massif` with a `massif` command and an entry in the applications menu. Updates follow how Massif was installed: the AppImage file or the archive's folder is replaced in place, while a `.deb` install, which only the administrator can change, gets the new `.deb` downloaded and opened for the system to install.
