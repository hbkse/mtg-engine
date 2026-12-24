use crate::helpers::*;
use crate::ids::SOLDIER_OF_FORTUNE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Soldier of Fortune: {R}, {T}: Target player shuffles their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLDIER_OF_FORTUNE,
        "Soldier of Fortune",
        "{R}",
        &["Human", "Mercenary"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Shuffle {
                player: PlayerRef::Target(0),
            },
        )
        .with_text("{R}, {T}: Target player shuffles their library."),
    )
}
