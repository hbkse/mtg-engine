use crate::ids::EDGEWALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Edgewalker: Cleric spells you cast cost {W}{B} less to cast. This effect reduces only the amount of colored mana you pay. (For example, if you cast a Cleric spell with mana cost {1}{W}, it costs {1} to cast.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EDGEWALKER,
        "Edgewalker",
        "{1}{W}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::Static(
        StaticAbility::cost_reduction_mana(ObjectFilter::spell().subtype("Cleric"), "{W}{B}")
            .reducing_only_colored_mana(),
    ))
}
