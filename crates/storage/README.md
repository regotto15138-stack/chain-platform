存储层

```text
                Runtime
                    │
                    ▼
             State Manager
                    │
        ┌───────────┴───────────┐
        ▼                       ▼
   State Cache            State Version
        │                       │
        └───────────┬───────────┘
                    ▼
                Provider
                    │
         ┌──────────┴──────────┐
         ▼                     ▼
      BlockStore          StateStore
         │                     │
         └──────────┬──────────┘
                    ▼
                RocksDB
```