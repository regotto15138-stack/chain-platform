use crate::component::Component;
use anyhow::{bail, Result};
use std::collections::{
    HashMap,
    VecDeque,
};

pub struct DependencyGraph;

impl DependencyGraph {

    pub fn sort(components: &[Box<dyn Component>]) -> Result<Vec<String>> {

        let mut indegree = HashMap::<String, usize>::new();

        let mut graph = HashMap::<String, Vec<String>>::new();

        for c in components {
            let name = c.name().to_string();

            indegree.entry(name.clone()).or_insert(0);

            graph.entry(name.clone()).or_default();

            for dep in c.dependencies() {
                graph.entry(dep.to_string()).or_default().push(name.clone());

                *indegree.entry(name.clone()).or_insert(0) += 1;
            }
        }

        let mut queue = VecDeque::new();

        for (name, degree) in &indegree {
            if *degree == 0 {
                queue.push_back(name.clone());
            }
        }

        let mut order = vec![];

        while let Some(node) = queue.pop_front() {
            order.push(node.clone());

            if let Some(children) = graph.get(&node) {
                for child in children {
                    let degree = indegree.get_mut(child).unwrap();

                    *degree -= 1;

                    if *degree == 0 {
                        queue.push_back(child.clone());
                    }
                }
            }
        }

        if order.len() != components.len() {
            bail!("cyclic dependency detected");
        }

        Ok(order)
    }
}
