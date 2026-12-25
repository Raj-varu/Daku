const body = 'Hello, World!';
Bun.serve({
  hostname: '127.0.0.1',
  port: 38080,
  fetch() {
    return new Response(body, { headers: { 'content-type': 'text/plain', 'connection': 'keep-alive' } });
  },
});
