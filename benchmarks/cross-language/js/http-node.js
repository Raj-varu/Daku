const http = require('node:http');
const body = Buffer.from('Hello, World!');
http.createServer((req, res) => {
  res.writeHead(200, { 'content-type': 'text/plain', 'content-length': body.length, 'connection': 'keep-alive' });
  res.end(body);
}).listen(38080, '127.0.0.1');
