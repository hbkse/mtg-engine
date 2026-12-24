use crate::helpers::*;
use crate::ids::NECROSQUITO;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Necrosquito: Flying
// This creature enters with two oil counters on it.
// This creature gets +1/+1 for each oil counter on it.
// Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROSQUITO,
        "Necrosquito",
        "{3}{B}",
        &["Phyrexian", "Insect"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(oil()),
        },
        toughness: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(oil()),
        },
    }))
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                artifact_or_creature().you_control().other(),
                FilterZone::Battlefield,
            ),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature."),
    )
}
