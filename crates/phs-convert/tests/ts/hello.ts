interface Item {
  name: string;
  price: number;
}

const items: Item[] = [
  { name: "bamboo", price: 10 },
  { name: "tea", price: 25 },
];

let total = 0;
for (const item of items) {
  total += item.price;
}

console.log(`items=${items.length} total=${total}`);
