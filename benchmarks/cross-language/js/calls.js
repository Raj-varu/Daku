function transform(x) { return x * 3 + 1; }
let checksum = 0;
for (let i = 0; i < 10_000_000; i++) checksum += transform(i);
console.log(`RESULT|calls|${checksum}`);
