const values = [];
for (let i = 0; i < 1_000_000; i++) values.push(i);
let checksum = 0;
for (let i = 0; i < values.length; i++) checksum += values[i];
console.log(`RESULT|array|${checksum}`);
