const values = [];
for (let i = 0; i < 500_000; i++) values.push(i);
const mapped = values.map(x => x * 2);
const filtered = mapped.filter(x => x > 500_000);
const checksum = filtered.reduce((acc, x) => acc + x, 0);
console.log(`RESULT|hof|${checksum}`);
