# Benchmark results

These are **informal local** numbers from a laptop, run with [`run.sh`](run.sh) on December 2, 2026. They are not a lab benchmark. Use them to see the direction and size of the difference, not as exact figures.

## Setup

- **Machine:** Intel Core i5-10210U (4 cores / 8 threads), 11 GiB RAM, Ubuntu 24.04 on WSL2 (Windows 11)
- **Database:** MySQL 8.0.46 on the same machine; each app has its own database with the same 200 rows
- **Laravel Rust:** `laravel-rust` 0.1.4 (beta), Rust 1.100.1, `cargo build --release`, `APP_ENV=production`, `APP_DEBUG=false`
- **Laravel PHP:** Laravel 13.45 with Octane 2.26 on FrankenPHP (PHP 8.6, OPcache on, no Xdebug), `php artisan optimize`, `APP_ENV=production`, `APP_DEBUG=false`
- **Load:** [oha](https://github.com/hatoo/oha) 1.17, 50 concurrent connections, 3 s warm-up, then 20 s per endpoint. Only one app runs at a time.
- **Endpoints:**
  - `GET /api/tasks` returns all 200 tasks as JSON
  - `GET /api/tasks/1` returns one task through route-model binding
- Every measured response was a `200`.

## Run A: PHP with 8 workers (one per CPU thread)

| Endpoint | Laravel Rust | Laravel PHP | Rust advantage |
| --- | --- | --- | --- |
| `GET /api/tasks` (200 rows), req/s | **1,397** | 98 | ~14× |
| p50 / p95 latency | **32 / 60 ms** | 510 / 594 ms | |
| `GET /api/tasks/1`, req/s | **8,412** | 1,134 | ~7.4× |
| p50 / p95 latency | **5.6 / 8.9 ms** | 41.7 / 60.6 ms | |
| Memory idle → after load | **49 → 72 MB** | 271 → 248 MB | ~3.5× less |

## Run B: PHP with 4 workers (same as the official Laravel benchmark)

| Endpoint | Laravel Rust | Laravel PHP |
| --- | --- | --- |
| `GET /api/tasks`, req/s | **1,342** | 65 |
| `GET /api/tasks/1`, req/s | **5,876** | 764 |
| Memory after load | **74 MB** | 226 MB |

## Build times: the cost of Rust

| | Laravel Rust | Laravel PHP |
| --- | --- | --- |
| Cold release build (all dependencies) | **10 min 13 s** | none (no build step) |
| Edit one handler, then dev build | 2.6 s | 0 s |
| Edit one handler, then release build | 21 s | 0 s |
| Deploy artifact | one 70 MB binary (migrations included) | source + `vendor/` |

## Caveats

- **Run on one laptop under WSL2:** the load generator, the app, and MySQL all share the same CPU.
- **Simple app:** the app is intentionally simple. Real apps with heavier queries are more database-bound, so the gap would likely shrink.
- **Mid-load memory:** memory is resident set size sampled after the load ends.
- **Beta software:** Laravel Rust is a beta, so numbers may change before 1.0.
- **Comparison with the official benchmark:** Laravel's own [benchmark post](https://laravel.com/blog/laravel-rust-benchmark) reports a similar direction (1,774 vs 97 req/s on a list endpoint). It uses a different method: a ramp to 2,000 RPS on Laravel Cloud.

## Lesson learned while benchmarking

The first run showed Laravel Rust at roughly 29,000 req/s. **Every one of those responses was a `400`.** In production, Laravel Rust only answers requests for the host in `APP_URL` (trusted hosts), and the benchmark was hitting `127.0.0.1` while `APP_URL` was `localhost`. Always check the status codes in your benchmark output.

PHP had a matching trap: `php artisan optimize` caches the config from `.env` (`APP_DEBUG=true`), so production environment variables set afterwards are ignored. Set them before you run `optimize`.
