use crate::helpers::*;
use crate::ids::HUATLI_RADIANT_CHAMPION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Huatli, Radiant Champion: +1: Put a loyalty counter on Huatli for each creature you control.
// −1: Target creature gets +X/+X until end of turn, where X is the number of creatures you control.
// −8: You get an emblem with "Whenever a creature you control enters, you may draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        HUATLI_RADIANT_CHAMPION,
        "Huatli, Radiant Champion",
        "{2}{G}{W}",
        "Huatli",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::Loyalty,
                count: count(creatures_you_control()),
            },
        )
        .with_text("+1: Put a loyalty counter on Huatli for each creature you control."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: count(creatures_you_control()),
                toughness: count(creatures_you_control()),
            },
        )
        .with_text("−1: Target creature gets +X/+X until end of turn, where X is the number of creatures you control."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::enters(creatures_you_control()),
                    vec![],
                    Effect::Optional {
                        effect: Box::new(Effect::draw(1)),
                    },
                )
                .with_text("Whenever a creature you control enters, you may draw a card.")],
            },
        )
        .with_text("−8: You get an emblem with \"Whenever a creature you control enters, you may draw a card.\""),
    )
}
