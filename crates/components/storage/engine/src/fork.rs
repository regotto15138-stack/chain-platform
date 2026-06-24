use std::collections::HashMap;

pub struct ForkNode {
    pub slot: u64,

    pub parent: u64,

    pub children: Vec<u64>,
}

pub struct ForkTree {
    pub root: u64,

    pub nodes: HashMap<u64, ForkNode>,
}

impl ForkTree {
    pub fn new(root: u64) -> Self {
        let mut nodes = HashMap::new();

        nodes.insert(
            root,
            ForkNode {
                slot: root,
                parent: 0,
                children: vec![],
            },
        );

        Self { root, nodes }
    }

    pub fn add_child(&mut self, parent: u64, child: u64) {
        self.nodes.insert(
            child,
            ForkNode {
                slot: child,
                parent,
                children: vec![],
            },
        );

        self.nodes.get_mut(&parent).unwrap().children.push(child);
    }

    pub fn set_root(&mut self, slot: u64) {
        self.root = slot;
    }

    pub fn print(&self) {
        println!();
        println!("Fork Tree");
        println!("=========");

        for node in self.nodes.values() {
            println!(
                "slot={} parent={:?} children={:?}",
                node.slot, node.parent, node.children
            );
        }
    }
}
