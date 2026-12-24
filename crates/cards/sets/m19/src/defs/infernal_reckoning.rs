use crate::ids::INFERNAL_RECKONING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Infernal Reckoning: Exile target colorless creature. You gain life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INFERNAL_RECKONING, "Infernal Reckoning", "{B}").spell(
        // Rule 105.2c: colorless is having no color.
        vec![TargetSpec::object(ObjectFilter::creature().with(
            Predicate::Not(Box::new(Predicate::Color(vec![
                Color::White,
                Color::Blue,
                Color::Black,
                Color::Red,
                Color::Green,
            ]))),
        ))],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rule 608.2h: its power as it last existed on the battlefield.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
