use crate::helpers::*;
use crate::ids::TASTE_OF_PARADISE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Taste of Paradise: As an additional cost to cast this spell, you may pay {1}{G} any number of times.
// You gain 3 life plus an additional 3 life for each additional {1}{G} you paid.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TASTE_OF_PARADISE, "Taste of Paradise", "{3}{G}")
        .with_ability(Ability::RepeatableAdditionalCost(cost("{1}{G}")))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Plus(
                    Box::new(Amount::Scaled(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::TimesPaid(0),
                        }),
                        3,
                    )),
                    3,
                ),
            },
        )
}
