use crate::helpers::*;
use crate::ids::RUIN_CRAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Ruin Crab: Landfall — Whenever a land you control enters, each opponent mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUIN_CRAB, "Ruin Crab", "{U}", &["Crab"], 0, 3).with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(3),
            },
        )
        .with_text(
            "Landfall — Whenever a land you control enters, each opponent mills three cards.",
        ),
    )
}
