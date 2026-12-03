package ch.plan44.localsites;

import java.net.URI;

/** TXT data is confined to a path and cannot supply another scheme or host. */
public final class SiteUrl {
    private SiteUrl() {}
    public static String build(boolean secure, String host, int port, String path) {
        if (host == null || host.isEmpty() || port < 1 || port > 65535)
            throw new IllegalArgumentException("Invalid website address");
        String scheme = secure ? "https" : "http";
        if (host.contains(":")) host = "[" + host.replace("%", "%25") + "]";
        String authority = host + ((port == (secure ? 443 : 80)) ? "" : ":" + port);
        if (path == null || path.isEmpty()) path = "/";
        if (!path.startsWith("/")) path = "/" + path;
        path = path.replace("\\", "%5C").replace(" ", "%20");
        URI result = URI.create(scheme + "://" + authority + path);
        if (!authority.equals(result.getRawAuthority()) || !scheme.equals(result.getScheme()))
            throw new IllegalArgumentException("Invalid advertised path");
        return result.toASCIIString();
    }
}
