use super::ElasticReader;

/// Gathers the consecutive blocs that share a schema and are flagged as grouped.
///
/// Returns the blocs in their order, in runs: a run of several blocs is a group.
pub fn merge(blocs: Vec<ElasticReader>) -> Vec<Vec<ElasticReader>> {
    let mut runs: Vec<Vec<ElasticReader>> = Vec::new();
    let mut is_run_open = false;

    for bloc in blocs {
        let grouped = bloc.flag("group");
        let joins = grouped && is_run_open && runs.last().is_some_and(|run| run[0].schema_id() == bloc.schema_id());

        match runs.last_mut() {
            Some(run) if joins => run.push(bloc),
            _ => {
                runs.push(vec![bloc]);
                is_run_open = grouped;
            }
        }
    }

    runs
}
