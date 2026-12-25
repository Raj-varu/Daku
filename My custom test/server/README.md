# DakuShop E-Commerce Server

An e-commerce HTTP API built in **Daku v1.0.0** using `Daku.app()` and the Pure-Daku **`mongoose`** ODM (`daku_modules/mongoose`).

## Run the Server

From `E:\Projects\Daku`:

```powershell
.\target\release\daku.exe run "My custom test/server/server.daku"
```

## Endpoints

| Method | Path | Description |
| :--- | :--- | :--- |
| `GET` | `/health` | 0ms static bypass health check |
| `GET` | `/` | API overview and route list |
| `GET` | `/api/products` | List all products from `ecommerce.redb` |
| `GET` | `/api/products/1` | Get product 1 |
| `GET` | `/api/products/2` | Get product 2 |
| `GET` | `/api/products/3` | Get product 3 |
| `GET` | `/api/cart` | View current cart |
| `POST` | `/api/cart/add` | Add item to cart and persist |
| `GET` | `/api/orders` | View order `order_1001` |
| `POST` | `/api/orders/checkout` | Place a new order (`order_1002`) |
