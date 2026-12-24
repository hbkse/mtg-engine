use crate::ids::RASHIDA_SCALEBANE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rashida Scalebane: {T}: Destroy target attacking or blocking Dragon. It can't be regenerated. You gain life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RASHIDA_SCALEBANE,
        "Rashida Scalebane",
        "{3}{W}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Dragon").in_combat(),
            )],
            Effect::seq(vec![
                Effect::destroy_no_regeneration(Objects::Target(0)),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("{T}: Destroy target attacking or blocking Dragon. It can't be regenerated. You gain life equal to its power."),
    )
}
