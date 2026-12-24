use crate::ids::SEVER_SOUL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sever Soul: Destroy target nonblack creature. It can't be regenerated. You gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEVER_SOUL, "Sever Soul", "{3}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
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
