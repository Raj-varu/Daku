const item = { x: 0, y: 7 };
let checksum = 0;
for (let i = 0; i < 5_000_000; i++) {
  item.x = i;
  checksum += item.x + item.y;
}
console.log(`RESULT|object|${checksum}`);
