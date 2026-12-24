use crate::helpers::*;
use crate::ids::VEDALKEN_ENTRANCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vedalken Entrancer: {U}, {T}: Target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_ENTRANCER,
        "Vedalken Entrancer",
        "{3}{U}",
        &["Vedalken", "Wizard"],
        1,
        4,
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
