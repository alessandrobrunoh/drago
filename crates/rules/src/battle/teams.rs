//! Splits the people who wait into two teams.

use super::Team;
use crate::config::TEAM_SIZE;

const SIDE: usize = TEAM_SIZE + 1;

/// Gives a team to each group, listed from the one that has waited longest.
/// Groups are never divided and teams differ by one person at most. As many
/// people as possible play; with the same number, those who waited longer.
/// `None` for the groups that keep waiting, or for everything if nobody can play.
pub fn split(groups: &[usize]) -> Option<Vec<Option<Team>>> {
    // For every size of the two teams, how much the people in them have waited.
    let mut best = [[None::<usize>; SIDE]; SIDE];
    best[0][0] = Some(0);
    // The team that each group joins to reach those sizes.
    let mut choices = Vec::with_capacity(groups.len());
    for (index, &size) in groups.iter().enumerate() {
        let wait = (groups.len() - index) * size;
        let mut next = best;
        let mut choice = [[None; SIDE]; SIDE];
        for (blue, row) in best.iter().enumerate() {
            for (red, before) in row.iter().enumerate() {
                let Some(before) = before else { continue };
                for team in Team::ALL {
                    let (blue, red) = match team {
                        Team::Blue => (blue + size, red),
                        Team::Red => (blue, red + size),
                    };
                    if blue < SIDE && red < SIDE && next[blue][red] < Some(before + wait) {
                        next[blue][red] = Some(before + wait);
                        choice[blue][red] = Some(team);
                    }
                }
            }
        }
        best = next;
        choices.push(choice);
    }

    let (mut blue, mut red) = (1..SIDE)
        .flat_map(|blue| (1..SIDE).map(move |red| (blue, red)))
        .filter(|(blue, red)| blue.abs_diff(*red) <= 1 && best[*blue][*red].is_some())
        .max_by_key(|&(blue, red)| (blue + red, best[blue][red]))?;
    let mut teams = vec![None; groups.len()];
    for (index, choice) in choices.iter().enumerate().rev() {
        teams[index] = choice[blue][red];
        match teams[index] {
            Some(Team::Blue) => blue -= groups[index],
            Some(Team::Red) => red -= groups[index],
            None => {}
        }
    }
    Some(teams)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes(groups: &[usize]) -> Option<[usize; 2]> {
        let teams = split(groups)?;
        let count = |wanted| {
            teams
                .iter()
                .zip(groups)
                .filter(|(team, _)| **team == Some(wanted))
                .map(|(_, size)| size)
                .sum()
        };
        Some([count(Team::Blue), count(Team::Red)])
    }

    #[test]
    fn everybody_plays_when_possible() {
        assert_eq!(sizes(&[1, 1]), Some([1, 1]));
        assert_eq!(sizes(&[1; 20]), Some([10, 10]));
        let odd = sizes(&[1; 7]).unwrap();
        assert_eq!((odd[0] + odd[1], odd[0].abs_diff(odd[1])), (7, 1));
        assert_eq!(sizes(&[5, 5, 5, 5]), Some([10, 10]));
        // Two against two, never the couple against one alone twice.
        assert_eq!(sizes(&[2, 1, 1]), Some([2, 2]));
        assert_eq!(sizes(&[3, 2, 2, 1]), Some([4, 4]));
    }

    #[test]
    fn groups_without_opponents_wait() {
        assert_eq!(split(&[]), None);
        assert_eq!(split(&[1]), None);
        assert_eq!(split(&[5, 1]), None);
        assert_eq!(split(&[5]), None);
        // The large group waits while the others play.
        let teams = split(&[5, 1, 1]).unwrap();
        assert!(teams[0].is_none() && teams[1].is_some() && teams[2].is_some());
    }

    #[test]
    fn who_came_first_plays_first() {
        let teams = split(&[1; 25]).unwrap();
        assert!(teams[..20].iter().all(Option::is_some));
        assert!(teams[20..].iter().all(Option::is_none));
    }
}
