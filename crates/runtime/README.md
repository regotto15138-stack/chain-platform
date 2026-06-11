运行层

节点运行状态
```text
                    Node
                      │
 ┌────────────────────┼────────────────────┐
 │                    │                    │
 ▼                    ▼                    ▼
RPC               Network            Consensus
 │                    │                    │
 └────────────┬───────┴──────────────┬─────┘
              │                      │
              ▼                      ▼
          EventBus             Ledger
              │
              ▼
          Scheduler
              │
              ▼
           Runtime
              │
              ▼
          Executor
              │
              ▼
            State
              │
              ▼
           Storage
```
    用户状态
    系统状态