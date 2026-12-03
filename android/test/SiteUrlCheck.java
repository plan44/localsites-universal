package ch.plan44.localsites;
public final class SiteUrlCheck {
    private static void equal(String expected, String actual) {
        if (!expected.equals(actual)) throw new AssertionError(actual + " != " + expected);
    }
    public static void main(String[] args) {
        equal("http://192.168.2.5:8080/admin/?a=1", SiteUrl.build(false,"192.168.2.5",8080,"admin/?a=1"));
        equal("https://hub.local/a%20b", SiteUrl.build(true,"hub.local",443,"/a%20b"));
        equal("http://[fd00::1]/", SiteUrl.build(false,"fd00::1",80,""));
        equal("http://[fe80::1%25wlan0]/", SiteUrl.build(false,"fe80::1%wlan0",80,"/"));
        for (String path : new String[]{"//evil.example/", "https://evil.example/", "/\\evil.example/", "/%2Fexample/", "/a b"}) {
            java.net.URI result = java.net.URI.create(SiteUrl.build(false,"192.168.2.5",80,path));
            equal("192.168.2.5", result.getHost());
            equal("http", result.getScheme());
        }
        for (int port : new int[]{0,-1,65536}) {
            try { SiteUrl.build(false,"router.local",port,"/"); throw new AssertionError("Accepted port " + port); }
            catch (IllegalArgumentException expected) {}
        }
        System.out.println("PASS: HTTP/HTTPS, ports, TXT paths, IPv6, authority isolation");
    }
}
