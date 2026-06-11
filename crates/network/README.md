通讯层

1.外部 rpc json 报文
2.节点内部通讯 tokio channel
3.节点间通讯 grpc
4.节点间广播 p2p
```text
client
  │
  ▼

JSON-RPC(WebSocket)

  │
  ▼

RPC Gateway

  │
  ▼

tokio channel

  │
  ▼

Runtime
├── Mempool
├── Executor
├── StateDB
├── Consensus
└── Scheduler

  │
  ▼

gRPC

  │
  ▼

Other Validators

  │
  ▼

P2P Layer
├── Discovery
├── Gossip
├── Broadcast
└── Sync

  │
  ▼

Kafka/NATS（可选）
```

外部访问     -> JSON-RPC(jsonrpsee)
内部模块     -> tokio::mpsc
节点间同步   -> gRPC(tonic)
交易广播     -> P2P(libp2p)
异步事件总线  -> NATS/Kafka