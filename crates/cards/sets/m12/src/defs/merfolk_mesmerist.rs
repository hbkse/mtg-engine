use crate::helpers::*;
use crate::ids::MERFOLK_MESMERIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Merfolk Mesmerist: {U}, {T}: Target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_MESMERIST,
        "Merfolk Mesmerist",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("{U}, {T}: Target player mills two cards."),
    )
}
