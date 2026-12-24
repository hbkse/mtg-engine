use crate::helpers::*;
use crate::ids::THALLID_OMNIVORE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Thallid Omnivore: {1}, Sacrifice another creature: This creature gets +2/+2 until end of turn. If a Saproling was sacrificed this way, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALLID_OMNIVORE,
        "Thallid Omnivore",
        "{3}{B}",
        &["Fungus"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::creature().other()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 2),
                // Rule 608.2h: judged as it last existed (a token is gone).
                Effect::when(
                    Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Saproling"),
                    },
                    Effect::gain_life(2),
                ),
            ]),
        )
        .with_text("{1}, Sacrifice another creature: This creature gets +2/+2 until end of turn. If a Saproling was sacrificed this way, you gain 2 life."),
    )
}
