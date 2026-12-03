package ch.plan44.localsites;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.widget.*;
import java.util.List;

/** A foreground-only list, with no tray, notifications, or startup service. */
public final class MainActivity extends Activity {
    private LinearLayout rows;
    private AndroidDiscovery discovery;
    private int dp(float value) { return Math.round(value * getResources().getDisplayMetrics().density); }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.WHITE);
        // Target 35 draws edge to edge. Keep every row clear of cutouts and system bars.
        root.setOnApplyWindowInsetsListener((view, insets) -> {
            if (android.os.Build.VERSION.SDK_INT >= 35) {
                android.graphics.Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                view.setPadding(bars.left, bars.top, bars.right, bars.bottom);
            }
            return insets;
        });
        LinearLayout header = new LinearLayout(this);
        header.setGravity(Gravity.CENTER_VERTICAL);
        header.setPadding(dp(20), dp(14), dp(20), dp(14));
        header.setBackground(new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,
            new int[]{0xFFEFFCFF, 0xFFC7F4FA}));
        ImageView icon = new ImageView(this);
        icon.setImageResource(R.drawable.app_icon);
        icon.setContentDescription("LocalSites icon, original artwork by plan44");
        header.addView(icon, new LinearLayout.LayoutParams(dp(44), dp(44)));
        LinearLayout about = new LinearLayout(this);
        about.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams aboutLayout = new LinearLayout.LayoutParams(0, -2, 1);
        aboutLayout.setMarginStart(dp(12));
        header.addView(about, aboutLayout);
        TextView title = text("LocalSites", 20, Color.BLACK);
        title.setTypeface(null, Typeface.BOLD);
        about.addView(title);
        TextView info = text("Websites on your local network\n0.1.0 · About · icons © plan44", 12, 0xFF345B68);
        about.addView(info);
        info.setContentDescription("About LocalSites. Version 0.1.0. Finds Bonjour websites on your local network and opens your default browser. Original icons copyright plan44.");
        root.addView(header);
        View rule = new View(this);
        rule.setBackgroundColor(0xFFB7C5CA);
        root.addView(rule, new LinearLayout.LayoutParams(-1, dp(1)));
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        rows = new LinearLayout(this);
        rows.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(rows, new ScrollView.LayoutParams(-1, -2));
        root.addView(scroll, new LinearLayout.LayoutParams(-1, 0, 1));
        setContentView(root);
        discovery = new AndroidDiscovery(this, this::showSites);
        showSites(java.util.Collections.emptyList(), null);
    }

    private TextView text(String label, int sp, int color) {
        TextView text = new TextView(this);
        text.setText(label);
        text.setTextSize(sp);
        text.setTextColor(color);
        return text;
    }

    void showSites(List<AndroidDiscovery.Site> sites, String error) {
        rows.removeAllViews();
        if (sites.isEmpty() || error != null) {
            TextView status = text(error != null ? error : "Looking for local websites…\nConnect to the same Wi-Fi as your devices.", 15, 0xFF52656C);
            status.setPadding(dp(20), dp(20), dp(20), dp(20));
            status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
            rows.addView(status);
        }
        for (AndroidDiscovery.Site site : sites) {
            TextView row = text(site.name + (site.secure ? " 🔒" : ""), 17, Color.BLACK);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding(dp(20), dp(12), dp(20), dp(12));
            row.setMinHeight(dp(48));
            row.setSingleLine(true);
            row.setEllipsize(TextUtils.TruncateAt.END);
            row.setContentDescription(site.name + (site.secure ? ", secure website" : "") + ", open in default browser");
            android.util.TypedValue ripple = new android.util.TypedValue();
            getTheme().resolveAttribute(android.R.attr.selectableItemBackground, ripple, true);
            row.setBackgroundResource(ripple.resourceId);
            row.setOnClickListener(view -> openSite(site.url));
            rows.addView(row, new LinearLayout.LayoutParams(-1, -2));
            View divider = new View(this);
            divider.setBackgroundColor(0xFFD0D2D4);
            LinearLayout.LayoutParams line = new LinearLayout.LayoutParams(-1, Math.max(1, dp(0.33f)));
            line.setMarginStart(dp(20));
            rows.addView(divider, line);
        }
    }

    private void openSite(String url) {
        try {
            startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)).addCategory(Intent.CATEGORY_BROWSABLE));
        } catch (ActivityNotFoundException | SecurityException error) {
            Toast.makeText(this, "No browser is available to open this website.", Toast.LENGTH_LONG).show();
        }
    }
    @Override public void onStart() { super.onStart(); discovery.start(); }
    @Override public void onStop() { discovery.stop(); super.onStop(); }
}
