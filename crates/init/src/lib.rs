pub mod app_config;
pub mod loader;
pub mod cli;
pub mod component;
pub mod context;
pub mod registry;
pub mod bootstrap;
mod dependency_graph;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
