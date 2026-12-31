use crate::helpers::*;
use crate::ids::GRIM_GUARDIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Grim Guardian: Constellation — Whenever this creature or another enchantment you control enters, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIM_GUARDIAN, "Grim Guardian", "{2}{B}", &["Zombie"], 1, 4)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(
                constellation_with_this(),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Constellation — Whenever this creature or another enchantment you control enters, each opponent loses 1 life."),
        )
}
