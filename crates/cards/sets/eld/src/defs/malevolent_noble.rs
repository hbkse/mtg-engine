use crate::helpers::*;
use crate::ids::MALEVOLENT_NOBLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Malevolent Noble: {2}, Sacrifice an artifact or another creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        MALEVOLENT_NOBLE,
        "Malevolent Noble",
        "{1}{B}",
        &["Human", "Noble"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().any_of(vec![
                    any().with_type(CardType::Artifact),
                    any().with_type(CardType::Creature).other(),
                ])),
            ],
            vec![],
            mtg_engine_core::effect::Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "{2}, Sacrifice an artifact or another creature: Put a +1/+1 counter on this creature.",
        ),
    )
}
