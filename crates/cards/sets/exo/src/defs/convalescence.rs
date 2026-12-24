use crate::ids::CONVALESCENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Convalescence: At the beginning of your upkeep, if you have 10 or less life, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONVALESCENCE, "Convalescence", "{1}{W}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 11,
            })),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_text(
            "At the beginning of your upkeep, if you have 10 or less life, you gain 1 life.",
        ),
    )
}
