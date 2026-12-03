package ch.plan44.localsites;

import android.content.Context;
import android.net.*;
import android.net.nsd.*;
import android.net.wifi.WifiManager;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import java.net.InetAddress;
import java.nio.charset.StandardCharsets;
import java.util.*;

/** Browse only. Android's system DNS-SD needs no bundled daemon or native ABI. */
final class AndroidDiscovery {
    static final class Site {
        final String name, url;
        final boolean secure;
        Site(String name, String url, boolean secure) { this.name = name; this.url = url; this.secure = secure; }
    }
    interface Observer { void changed(List<Site> sites, String error); }
    private final NsdManager nsd;
    private final WifiManager wifi;
    private final ConnectivityManager connectivity;
    private final Observer observer;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Map<String, Site> sites = new HashMap<>();
    private final Map<String, NsdServiceInfo> known = new LinkedHashMap<>();
    private final List<NsdManager.DiscoveryListener> browsers = new ArrayList<>();
    private final Map<String, NsdManager.ServiceInfoCallback> watches = new HashMap<>();
    private final ArrayDeque<NsdServiceInfo> pending = new ArrayDeque<>();
    private WifiManager.MulticastLock multicast;
    private ConnectivityManager.NetworkCallback networkCallback;
    private boolean active, resolving;
    private int session;
    private String error;

    AndroidDiscovery(Context context, Observer observer) {
        nsd = (NsdManager) context.getSystemService(Context.NSD_SERVICE);
        wifi = (WifiManager) context.getApplicationContext().getSystemService(Context.WIFI_SERVICE);
        connectivity = (ConnectivityManager) context.getSystemService(Context.CONNECTIVITY_SERVICE);
        this.observer = observer;
    }
    void start() {
        if (active) return;
        active = true;
        session++;
        error = null;
        try {
            if (wifi != null) {
                multicast = wifi.createMulticastLock("LocalSites foreground discovery");
                multicast.setReferenceCounted(false);
                multicast.acquire();
            }
            browse("_http._tcp.");
            browse("_https._tcp.");
            networkCallback = new ConnectivityManager.NetworkCallback() {
                private boolean initial = true;
                @Override public void onAvailable(Network network) {
                    if (initial) { initial = false; return; }
                    main.post(() -> networkChanged());
                }
                @Override public void onLost(Network network) { main.post(() -> networkChanged()); }
            };
            connectivity.registerDefaultNetworkCallback(networkCallback);
            main.postDelayed(refresh, 30000);
        } catch (RuntimeException failure) {
            error = "Discovery unavailable. Check your Wi-Fi connection and reopen LocalSites.";
        }
        emit();
    }
    private void networkChanged() {
        if (!active) return;
        // Coalesce roaming events; NSD itself watches every connected network.
        main.removeCallbacks(restart);
        main.postDelayed(restart, 1000);
    }
    private final Runnable restart = () -> { if (active) { stop(); start(); } };
    private final Runnable refresh = new Runnable() {
        @Override public void run() {
            if (!active) return;
            for (NsdServiceInfo info : known.values())
                if (!watches.containsKey(key(info)) && !pending.contains(info)) pending.add(info);
            pump();
            main.postDelayed(this, 30000);
        }
    };
    private static String key(NsdServiceInfo info) {
        return info.getServiceType().replaceAll("\\.$", "").toLowerCase(Locale.ROOT) + ":" + info.getServiceName();
    }
    private void browse(String type) {
        final int token = session;
        NsdManager.DiscoveryListener listener = new NsdManager.DiscoveryListener() {
            private void dispatch(Runnable action) { main.post(() -> { if (active && session == token) action.run(); }); }
            @Override public void onDiscoveryStarted(String type) { dispatch(() -> { error = null; emit(); }); }
            @Override public void onDiscoveryStopped(String type) {}
            @Override public void onStartDiscoveryFailed(String type, int code) {
                dispatch(() -> {
                    try { nsd.stopServiceDiscovery(this); } catch (RuntimeException ignored) {}
                    browsers.remove(this);
                    error = "Cannot search this network. Check Wi-Fi; retrying…";
                    emit();
                    main.postDelayed(() -> { if (active && session == token) browse(type); }, 5000);
                });
            }
            @Override public void onStopDiscoveryFailed(String type, int code) {}
            @Override public void onServiceFound(NsdServiceInfo info) { dispatch(() -> found(info)); }
            @Override public void onServiceLost(NsdServiceInfo info) {
                dispatch(() -> {
                    String id = key(info);
                    known.remove(id);
                    pending.removeIf(item -> key(item).equals(id));
                    unwatch(id);
                    sites.remove(id);
                    emit();
                });
            }
        };
        nsd.discoverServices(type, NsdManager.PROTOCOL_DNS_SD, listener);
        browsers.add(listener);
    }
    private void found(NsdServiceInfo info) {
        String id = key(info);
        if (known.containsKey(id)) return;
        known.put(id, info);
        if (Build.VERSION.SDK_INT >= 34) watch(info);
        else { pending.add(info); pump(); }
    }
    @android.annotation.TargetApi(34)
    private void watch(NsdServiceInfo info) {
        final int token = session;
        String id = key(info);
        NsdManager.ServiceInfoCallback callback = new NsdManager.ServiceInfoCallback() {
            private boolean current() { return active && token == session && watches.get(id) == this; }
            @Override public void onServiceUpdated(NsdServiceInfo resolved) { if (current()) upsert(info, resolved); }
            @Override public void onServiceLost() { if (current()) { sites.remove(id); emit(); } }
            @Override public void onServiceInfoCallbackUnregistered() {}
            @Override public void onServiceInfoCallbackRegistrationFailed(int code) {
                if (!current()) return;
                watches.remove(id);
                main.postDelayed(() -> {
                    if (active && token == session && known.get(id) == info && !watches.containsKey(id)) watch(info);
                }, 5000);
            }
        };
        watches.put(id, callback);
        try { nsd.registerServiceInfoCallback(info, main::post, callback); }
        catch (RuntimeException failure) {
            watches.remove(id);
            pending.add(info);
            pump();
        }
    }
    private void unwatch(String id) {
        if (Build.VERSION.SDK_INT < 34) return;
        NsdManager.ServiceInfoCallback callback = watches.remove(id);
        if (callback != null) try { nsd.unregisterServiceInfoCallback(callback); } catch (RuntimeException ignored) {}
    }
    @SuppressWarnings("deprecation")
    private void pump() {
        if (!active || resolving || pending.isEmpty()) return;
        NsdServiceInfo request = pending.remove();
        final int token = session;
        resolving = true;
        try {
            nsd.resolveService(request, new NsdManager.ResolveListener() {
                private void complete(NsdServiceInfo resolved) {
                    main.post(() -> {
                        resolving = false;
                        if (active && token == session && known.get(key(request)) == request && resolved != null)
                            upsert(request, resolved);
                        pump();
                    });
                }
                @Override public void onResolveFailed(NsdServiceInfo info, int code) { complete(null); }
                @Override public void onServiceResolved(NsdServiceInfo info) { complete(info); }
            });
        } catch (RuntimeException failure) { resolving = false; main.postDelayed(this::pump, 1000); }
    }
    @SuppressWarnings("deprecation")
    private void upsert(NsdServiceInfo request, NsdServiceInfo info) {
        InetAddress address = info.getHost();
        if (Build.VERSION.SDK_INT >= 34) {
            List<InetAddress> addresses = info.getHostAddresses();
            if (!addresses.isEmpty()) {
                address = addresses.get(0);
                for (InetAddress candidate : addresses) if (candidate instanceof java.net.Inet4Address) { address = candidate; break; }
            }
        }
        if (address == null) return;
        boolean secure = request.getServiceType().startsWith("_https.");
        byte[] txt = info.getAttributes().get("path");
        String path = txt == null ? "/" : new String(txt, StandardCharsets.UTF_8);
        // getHostName may perform blocking reverse DNS; never do it on the UI thread.
        // API 26–35 NSD supplies addresses, not the original SRV hostname.
        String host = address.getHostAddress();
        if (secure && Build.VERSION.SDK_INT >= 36 && info.getHostname() != null)
            host = info.getHostname() + ".local";
        try {
            String url = SiteUrl.build(secure, host, info.getPort(), path);
            sites.put(key(request), new Site(request.getServiceName(), url, secure));
            error = null;
            emit();
        } catch (IllegalArgumentException invalidAdvertisement) { /* unusable service */ }
    }
    private void emit() {
        List<Site> ordered = new ArrayList<>(sites.values());
        ordered.sort(Comparator.comparing((Site site) -> site.name.toLowerCase(Locale.ROOT)).thenComparing(site -> site.secure));
        observer.changed(ordered, error);
    }
    void stop() {
        active = false;
        session++;
        main.removeCallbacks(refresh);
        main.removeCallbacks(restart);
        for (NsdManager.DiscoveryListener listener : browsers)
            try { nsd.stopServiceDiscovery(listener); } catch (RuntimeException ignored) {}
        browsers.clear();
        for (String id : new ArrayList<>(watches.keySet())) unwatch(id);
        if (networkCallback != null) {
            try { connectivity.unregisterNetworkCallback(networkCallback); } catch (RuntimeException ignored) {}
            networkCallback = null;
        }
        if (multicast != null && multicast.isHeld()) multicast.release();
        multicast = null;
        pending.clear();
        known.clear();
        sites.clear();
    }
}
