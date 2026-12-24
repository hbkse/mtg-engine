use crate::ids::SPELLWILD_OUPHE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetFilter};

// Spellwild Ouphe: Spells that target this creature cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLWILD_OUPHE,
        "Spellwild Ouphe",
        "{1}{G}",
        &["Ouphe"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::TargetingCostsLess {
        casters: Who::Any,
        target: TargetFilter::Object(ObjectFilter::attached_self()),
        amount: 2,
    }))
}
