package ch.plan44.localsites;

import android.app.*;
import android.content.*;
import android.graphics.Bitmap;
import android.net.nsd.*;
import android.os.*;
import android.view.View;
import android.widget.*;
import java.io.*;
import java.util.*;
import java.util.concurrent.*;

/** Separate test APK: no advertisers or example entries are included in the app. */
public final class DeviceCheck extends Instrumentation {
    private MainActivity activity;
    private NsdManager nsd;
    private final List<NsdManager.RegistrationListener> registrations = new ArrayList<>();
    private static void check(boolean condition, String message) { if (!condition) throw new AssertionError(message); }
    @Override public void onCreate(Bundle args) { super.onCreate(args); start(); }
    private void advertise(String name, String type, int port) throws Exception {
        CountDownLatch registered = new CountDownLatch(1);
        NsdServiceInfo info = new NsdServiceInfo();
        info.setServiceName(name);
        info.setServiceType(type);
        info.setPort(port);
        info.setAttribute("path", "/admin%20page/?a=1");
        NsdManager.RegistrationListener listener = new NsdManager.RegistrationListener() {
            @Override public void onServiceRegistered(NsdServiceInfo value) { registered.countDown(); }
            @Override public void onRegistrationFailed(NsdServiceInfo value, int code) {}
            @Override public void onServiceUnregistered(NsdServiceInfo value) {}
            @Override public void onUnregistrationFailed(NsdServiceInfo value, int code) {}
        };
        nsd.registerService(info, NsdManager.PROTOCOL_DNS_SD, listener);
        registrations.add(listener);
        check(registered.await(15, TimeUnit.SECONDS), "Test service registration timed out");
    }
    private TextView find(View view, String name) {
        if (view instanceof TextView && ((TextView)view).getText().toString().startsWith(name)) return (TextView)view;
        if (view instanceof android.view.ViewGroup) {
            android.view.ViewGroup group = (android.view.ViewGroup)view;
            for (int i=0; i<group.getChildCount(); i++) { TextView found = find(group.getChildAt(i), name); if (found != null) return found; }
        }
        return null;
    }
    private boolean contains(String name) {
        final boolean[] present = {false};
        runOnMainSync(() -> present[0] = find(activity.getWindow().getDecorView(), name) != null);
        return present[0];
    }
    private void awaitRow(String name, boolean wanted) throws Exception {
        long deadline = SystemClock.elapsedRealtime() + 30000;
        while (SystemClock.elapsedRealtime() < deadline) {
            if (contains(name) == wanted) return;
            Thread.sleep(200);
        }
        throw new AssertionError("Row " + name + " expected=" + wanted);
    }
    @Override public void onStart() {
        Bundle result = new Bundle();
        try {
            activity = (MainActivity)startActivitySync(new Intent(getTargetContext(), MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            waitForIdleSync();
            nsd = (NsdManager)getTargetContext().getSystemService(Context.NSD_SERVICE);
            advertise("LocalSites HTTP check", "_http._tcp.", 8088);
            advertise("LocalSites HTTPS check", "_https._tcp.", 8443);
            awaitRow("LocalSites HTTP check", true);
            awaitRow("LocalSites HTTPS check", true);
            final Intent[] opened = {null};
            ActivityMonitor monitor = new ActivityMonitor() {
                @Override public ActivityResult onStartActivity(Intent intent) {
                    if (Intent.ACTION_VIEW.equals(intent.getAction())) {
                        opened[0] = intent;
                        return new ActivityResult(Activity.RESULT_OK, null);
                    }
                    return null;
                }
            };
            addMonitor(monitor);
            runOnMainSync(() -> find(activity.getWindow().getDecorView(), "LocalSites HTTP check").performClick());
            waitForIdleSync();
            check(opened[0] != null && "http".equals(opened[0].getData().getScheme()), "HTTP browser intent missing");
            check(opened[0].getPackage() == null && opened[0].getComponent() == null, "Browser must use system default");
            check(opened[0].getData().toString().endsWith(":8088/admin%20page/?a=1"), "Port/TXT path not preserved");
            runOnMainSync(() -> find(activity.getWindow().getDecorView(), "LocalSites HTTPS check").performClick());
            waitForIdleSync();
            check("https".equals(opened[0].getData().getScheme()), "HTTPS browser intent missing");
            removeMonitor(monitor);
            nsd.unregisterService(registrations.remove(0));
            awaitRow("LocalSites HTTP check", false);
            // A controlled visual fixture, saved separately from real LAN screenshots.
            runOnMainSync(() -> activity.showSites(Arrays.asList(
                new AndroidDiscovery.Site("TurmDatenFass", "http://192.0.2.1/", false),
                new AndroidDiscovery.Site("Samsung CLX-3305 Hardturm", "http://192.0.2.2/", false),
                new AndroidDiscovery.Site("plan44.ch P44-DSB-X \"X ledchain\" #48902613", "http://192.0.2.3/", false),
                new AndroidDiscovery.Site("plan44.ch P44-DSB-X \"X HT Lock\" #46568320", "http://192.0.2.4/", false),
                new AndroidDiscovery.Site("plan44.ch P44-DSB-DEH \"DEH Hardturm\" #23930046", "http://192.0.2.5/", false),
                new AndroidDiscovery.Site("pixelboard", "http://192.0.2.6/", false),
                new AndroidDiscovery.Site("p44ttngw", "http://192.0.2.7/", false),
                new AndroidDiscovery.Site("p44sbb", "http://192.0.2.8/", false),
                new AndroidDiscovery.Site("dSS-Hardturm", "http://192.0.2.9/", false)), null));
            waitForIdleSync();
            Thread.sleep(500);
            File screenshot = new File(getTargetContext().getExternalFilesDir(null), "android-reference-fixture.png");
            try (FileOutputStream out = new FileOutputStream(screenshot)) {
                check(getUiAutomation().takeScreenshot().compress(Bitmap.CompressFormat.PNG, 100, out), "Screenshot failed");
            }
            result.putString("stream", "PASS: live HTTP/HTTPS discovery, service removal, default-browser intents, TXT path/port, screenshot " + screenshot);
            finish(Activity.RESULT_OK, result);
        } catch (Throwable failure) {
            result.putString("stream", "FAIL: " + failure);
            finish(Activity.RESULT_CANCELED, result);
        } finally {
            if (nsd != null) for (NsdManager.RegistrationListener listener : registrations)
                try { nsd.unregisterService(listener); } catch (RuntimeException ignored) {}
        }
    }
}
