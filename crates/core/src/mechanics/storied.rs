//! Storied (rule 702.195): a static ability (`StaticAbility::Storied`)
//! that gives its controller the enduring story designation
//! (`Player::enduring_story`, 702.195b) once they control three or more
//! permanents that are artifacts, Sagas and/or legendary; they keep it for
//! the rest of the game. "Any time": it's granted through the
//! `player_designations` extension point whenever a player would receive
//! priority, and through `designations_before_triggers` as each event
//! happens, before the game checks what it triggers; rule 702.195c:
//! continuous effects are reapplied before triggers are checked (the layer
//! system reads the designation on every query), so a story the event gave
//! already counts for what it triggers. "As long as / if you have
//! an enduring story" is `Condition::YouHaveEnduringStory`.

use crate::ability::{Ability, StaticAbility};
use crate::card::{CardType, Supertype};
use crate::i18n::msg;
use crate::state::GameState;

impl Ability {
    /// Storied (rule 702.195a).
    pub fn storied() -> Ability {
        Ability::Static(StaticAbility::Storied)
    }
}

/// Rule 702.195a: gives an enduring story to each player who controls a
/// permanent with storied and three or more artifacts, Sagas and/or
/// legendary permanents, and doesn't have one yet.
pub(crate) fn grant_enduring_stories(s: &mut GameState) {
    if s.players.iter().all(|p| !p.in_game() || p.enduring_story)
        || !s.could_have_static(|st| matches!(st, StaticAbility::Storied))
    {
        return;
    }
    let gaining: Vec<crate::ids::PlayerId> = {
        let _layers = s.layer_session();
        s.players
            .iter()
            .filter(|p| p.in_game() && !p.enduring_story)
            .map(|p| p.id)
            .filter(|p| {
                let storied = s.permanents().any(|o| {
                    o.controller == *p
                        && s.ability_list(o.id)
                            .iter()
                            .any(|a| matches!(a, Ability::Static(StaticAbility::Storied)))
                });
                let story = s
                    .permanents()
                    .filter(|o| o.controller == *p)
                    .filter(|o| {
                        s.characteristics_arc(o.id).is_some_and(|c| {
                            c.has_type(CardType::Artifact)
                                || c.subtypes.iter().any(|t| t == "Saga")
                                || c.supertypes.contains(&Supertype::Legendary)
                        })
                    })
                    .count();
                storied && story >= 3
            })
            .collect()
    };
    for p in gaining {
        s.player_mut(p).enduring_story = true;
        s.log(msg!("log-enduring-story", player = s.player_arg(p)));
    }
}
