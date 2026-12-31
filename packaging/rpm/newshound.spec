Name:           newshound
Version:        %{ver}
Release:        1
Summary:        Nana's Puzzle Search, a word search printed like an old newspaper
License:        LicenseRef-Newshound AND OFL-1.1
URL:            https://github.com/techytj/newshound
ExclusiveArch:  x86_64
AutoReqProv:    no
Requires:       alsa-lib, libglvnd-glx, libX11, libXi, libxkbcommon

%description
Big letters, a big word list, and a new puzzle whenever you like, made on your own
computer. Circle the hidden words with a red pencil, then use the letters left
over to work out the missing one.

%install
cp -a %{stage}/. %{buildroot}/

%files
/usr/bin/newshound
/usr/share/applications/newshound.desktop
/usr/share/icons/hicolor/*/apps/newshound.png
/usr/share/doc/newshound
