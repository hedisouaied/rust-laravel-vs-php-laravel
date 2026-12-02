Laravel Rust dropped its first beta yesterday. So I built the same app twice. 🦀🐘

Same Tasks app. Same routes, same React page, same tests, same MySQL database. Once in Laravel Rust, once in Laravel PHP 13. Then I compared everything.

What surprised me most: it still feels like Laravel.
Routes, resources, migrations, factories and tests read almost line-for-line the same. If you know Laravel, you can read Laravel Rust on day one.

What actually changed:

🔹 The model struct is the schema. Nullable columns are Option<T>, and a misspelled column is a compile error, not a 500 in production.
🔹 Forms must say who may submit them (#[validate(anyone)]), or the code won't compile.
🔹 redirect!(index) points to a function, not a route name string. Rename it and the build tells you.
🔹 Relationships are never lazy-loaded, so N+1 queries can't sneak in.
🔹 The whole app ships as one binary, with migrations compiled in.

The numbers (informal laptop benchmark, both apps tuned for production, PHP on Octane + FrankenPHP):

⚡ ~14× more requests/sec on a 200-row JSON list (1,397 vs 98)
⚡ ~7.4× on a single-row endpoint (8,412 vs 1,134)
💾 ~3.5× less memory (72 MB vs 248 MB)

The price: the first release build took 10 minutes, and every release rebuild takes about 21 seconds. With PHP you just hit refresh.

My favorite lesson: my first benchmark showed 29,000 req/s. Every single response was an HTTP 400 😅 In production, Laravel Rust only answers the host in APP_URL. Always check status codes before you trust a benchmark.

My take: it's not a PHP replacement today. It's a beta, and Laravel PHP isn't going anywhere. But this is the first time "Laravel" and "one fast, type-checked binary" fit in the same sentence. I'll be watching 1.0 closely.

Full code comparison and method are in the photos 👉

Would you try Laravel Rust on your next project? 👇

#Laravel #Rust #PHP #WebDevelopment #Backend #SoftwareEngineering
