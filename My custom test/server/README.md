# DakuShop E-Commerce Server

An experimental e-commerce backend HTTP API built with Daku, a Rust-based native backend language with JavaScript/TypeScript-inspired syntax. Daku is not a frontend or browser language. This example uses `Daku.app()` and a local Pure-Daku `mongoose`-style module backed by embedded storage.

## Run the Server

From `E:\Projects\Daku`:

```powershell
.\target\release\daku.exe run "My custom test/server/server.daku"
```

## Endpoints

| Method | Path | Description |
| :--- | :--- | :--- |
| `GET` | `/health` | static health check route |
| `GET` | `/` | API overview and route list |
| `GET` | `/api/products` | List all products from `ecommerce.redb` |
| `GET` | `/api/products/1` | Get product 1 |
| `GET` | `/api/products/2` | Get product 2 |
| `GET` | `/api/products/3` | Get product 3 |
| `GET` | `/api/cart` | View current cart |
| `POST` | `/api/cart/add` | Add item to cart and persist |
| `GET` | `/api/orders` | View order `order_1001` |
| `POST` | `/api/orders/checkout` | Place a new order (`order_1002`) |
