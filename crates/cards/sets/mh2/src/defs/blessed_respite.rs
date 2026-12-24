use crate::ids::BLESSED_RESPITE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blessed Respite: Target player shuffles their graveyard into their library. Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLESSED_RESPITE, "Blessed Respite", "{1}{G}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::card_in_graveyard().controlled_by_target(0)),
                position: LibraryPosition::Shuffled,
            },
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the
            // turn, covering creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
        ]),
    )
}
