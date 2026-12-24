use crate::ids::EXILE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Exile: Exile target nonwhite attacking creature. You gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXILE, "Exile", "{2}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::White).attacking(),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Its toughness as it last existed (608.2h).
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            },
        ]),
    )
}
