#[cfg(test)]
mod tests {
    use crate::connectors::{LocalConnector, traits::StorageConnector};

    #[test]
    fn test_exclude_directory() {
        let connector = LocalConnector::new();
        let path = String::from("home/astolic/node_modules/js/bin/index.js");
        let patterns = [String::from("*/node_modules/*")];
        assert_eq!(connector.should_exclude(&path, &patterns), true)
    }

    #[test]
    fn test_exclude_files() {
        let connector = LocalConnector::new();
        let path = String::from("home/astolic/node_modules/js/bin/index.js");
        let patterns = [String::from("*.js")];
        assert_eq!(connector.should_exclude(&path, &patterns), true)
    }

    #[test]
    fn test_not_excluding_files() {
        let connector = LocalConnector::new();
        let path = String::from("home/astolic/node_modules/js/bin/index.js");
        let patterns = [String::from("*.ts")];
        assert_eq!(connector.should_exclude(&path, &patterns), false)
    }

    #[test]
    fn test_exclude_dot_files() {
        let connector = LocalConnector::new();
        let dot_path = String::from("/home/astolic/.notok");
        let regular_path = String::from("/home/astolic/ok");

        let patterns = [String::from("**/.*")];

        assert_eq!(connector.should_exclude(&dot_path, &patterns), true);
        assert_eq!(connector.should_exclude(&regular_path, &patterns), false);
    }
}
