use crate::helpers::*;
use crate::ids::AMBASSADOR_LAQUATUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ambassador Laquatus: {3}: Target player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBASSADOR_LAQUATUS,
        "Ambassador Laquatus",
        "{1}{U}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{3}"))],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .with_text("{3}: Target player mills three cards."),
    )
}
