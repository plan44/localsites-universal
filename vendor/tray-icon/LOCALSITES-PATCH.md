Vendored tray-icon 0.27.0, retaining upstream licenses.

LocalSites now keeps MENU_ON_ACTIVATE=false in the ksni backend. With true,
ksni responds to Activate with UnknownMethod before calling our handler; some
Mint/Cinnamon panels do not turn that response into a menu. The app instead
handles TrayIconEvent::Click by opening a temporary menu process on primary
click. The exported DBusMenu remains available on secondary click. No GTK or
AppIndicator runtime dependency was added. Other platforms are unchanged.
