let a = 10000000;

const start = Date.now();
let b = 10;
while (a > b) {
    a--;
// console.log(a);
}
console.log(Date.now() - start);