let checksum = 0;
for (let i = 0; i < 50_000_000; i++) checksum += i;
console.log(`RESULT|numeric|${checksum}`);
