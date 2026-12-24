use crate::helpers::*;
use crate::ids::MARAUDING_RAPTOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, That};
use mtg_engine_core::target::ObjectFilter;

// Marauding Raptor: Creature spells you cast cost {1} less to cast.
// Whenever another creature you control enters, this creature deals 2 damage to it. If a Dinosaur is dealt damage this way, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARAUDING_RAPTOR,
        "Marauding Raptor",
        "{1}{R}",
        &["Dinosaur"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::seq(vec![
                Effect::damage(2, That::Triggering).named("damaged"),
                // Rule 120.3: "dealt damage this way".
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::creature()
                            .subtype("Dinosaur")
                            .among(Objects::named("damaged")),
                    },
                    Effect::pump_self(2, 0),
                ),
            ]),
        )
        .with_text("Whenever another creature you control enters, this creature deals 2 damage to it. If a Dinosaur is dealt damage this way, this creature gets +2/+0 until end of turn."),
    )
}
