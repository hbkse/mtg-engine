use crate::ids::HERALD_OF_SLAANESH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Herald of Slaanesh: Locus of Slaanesh — Demon spells you cast cost {2} less to cast.
// Other Demons you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_SLAANESH,
        "Herald of Slaanesh",
        "{2}{R}",
        &["Demon"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Demon"),
        amount: 2,
        per: None,
    }))
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Demon")
            .you_control()
            .other(),
        Keyword::Haste,
    ))
}
