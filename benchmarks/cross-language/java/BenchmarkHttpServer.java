import java.net.InetSocketAddress;
import java.util.concurrent.Executors;

public final class BenchmarkHttpServer {
  public static void main(String[] args) throws Exception {
    byte[] body = "Hello, World!".getBytes(java.nio.charset.StandardCharsets.UTF_8);
    var server = com.sun.net.httpserver.HttpServer.create(new InetSocketAddress("127.0.0.1", 38080), 0);
    server.setExecutor(Executors.newFixedThreadPool(32));
    server.createContext("/", exchange -> {
      exchange.getResponseHeaders().set("Content-Type", "text/plain");
      exchange.sendResponseHeaders(200, body.length);
      try (var out = exchange.getResponseBody()) { out.write(body); }
    });
    server.start();
  }
}
