mod input;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io,
    process::ExitCode,
};

type Graph<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

fn parse(input: &str) -> Result<Graph<'_>, String> {
    let mut graph = Graph::new();
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split_ascii_whitespace().collect();
        match fields.as_slice() {
            ["package", name] => {
                graph.entry(name).or_default();
            }
            ["depends", parent, child] => {
                graph.entry(parent).or_default().insert(child);
                graph.entry(child).or_default();
            }
            _ => {
                return Err(format!(
                    "line {}: expected package NAME or depends PARENT CHILD",
                    index + 1
                ))
            }
        }
    }
    Ok(graph)
}

fn ancestors<'a>(graph: &Graph<'a>, root: &'a str) -> BTreeMap<&'a str, &'a str> {
    let mut parent = BTreeMap::from([(root, root)]);
    let mut queue = VecDeque::from([root]);
    while let Some(node) = queue.pop_front() {
        for &child in &graph[node] {
            if let std::collections::btree_map::Entry::Vacant(entry) = parent.entry(child) {
                entry.insert(node);
                queue.push_back(child);
            }
        }
    }
    parent
}

fn plan<'a>(
    graph: &Graph<'a>,
    reachable: &BTreeMap<&'a str, &'a str>,
) -> Result<Vec<&'a str>, Vec<&'a str>> {
    let mut dependents: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut remaining = BTreeMap::new();
    for &node in reachable.keys() {
        remaining.insert(node, graph[node].len());
        for &child in &graph[node] {
            dependents.entry(child).or_default().push(node);
        }
    }
    let mut ready: BTreeSet<_> = remaining
        .iter()
        .filter_map(|(&name, &count)| (count == 0).then_some(name))
        .collect();
    let mut ordered = Vec::new();
    while let Some(node) = ready.pop_first() {
        ordered.push(node);
        if let Some(parents) = dependents.get(node) {
            for parent in parents {
                let count = remaining.get_mut(parent).expect("reachable parent");
                *count -= 1;
                if *count == 0 {
                    ready.insert(parent);
                }
            }
        }
    }
    let blocked: Vec<_> = remaining
        .into_iter()
        .filter_map(|(name, count)| (count > 0).then_some(name))
        .collect();
    if blocked.is_empty() {
        Ok(ordered)
    } else {
        Err(blocked)
    }
}

fn run() -> Result<bool, String> {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>()?;
    let input = input::text(io::stdin().lock(), 1024 * 1024).map_err(|e| e.to_string())?;
    let graph = parse(&input)?;
    let [mode, root, extra @ ..] = args.as_slice() else {
        return Err("usage: atto-dependency-analyzer plan ROOT | why ROOT TARGET".into());
    };
    if !graph.contains_key(root.as_str()) {
        return Err(format!("unknown root {root}"));
    }
    let reachable = ancestors(&graph, root);
    match (mode.as_str(), extra) {
        ("plan", []) => match plan(&graph, &reachable) {
            Ok(order) => {
                for name in order {
                    println!("{name}");
                }
                Ok(true)
            }
            Err(blocked) => {
                println!("blocked by dependency cycle: {}", blocked.join(", "));
                Ok(false)
            }
        },
        ("why", [target]) => {
            if !reachable.contains_key(target.as_str()) {
                println!("{target} is unreachable from {root}");
                return Ok(false);
            }
            let mut node = target.as_str();
            let mut chain = vec![node];
            while node != root {
                node = reachable[node];
                chain.push(node);
            }
            chain.reverse();
            println!("{}", chain.join(" -> "));
            Ok(true)
        }
        _ => Err("usage: atto-dependency-analyzer plan ROOT | why ROOT TARGET".into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reachable_plan_ignores_unrelated_cycle_and_deduplicates_edges() {
        let graph =
            parse("depends app util\ndepends app util\ndepends util base\ndepends cycle cycle")
                .unwrap();
        let found = ancestors(&graph, "app");
        assert_eq!(found["base"], "util");
        assert_eq!(plan(&graph, &found).unwrap(), ["base", "util", "app"]);
    }

    #[test]
    fn reports_nodes_blocked_by_reachable_cycle() {
        let graph = parse("depends app a\ndepends a b\ndepends b a").unwrap();
        assert_eq!(
            plan(&graph, &ancestors(&graph, "app")).unwrap_err(),
            ["a", "app", "b"]
        );
    }
}
