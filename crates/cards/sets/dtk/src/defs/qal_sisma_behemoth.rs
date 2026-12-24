use crate::ids::QAL_SISMA_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Qal Sisma Behemoth: This creature can't attack or block unless you pay {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QAL_SISMA_BEHEMOTH,
        "Qal Sisma Behemoth",
        "{2}{R}",
        &["Ogre", "Warrior"],
        5,
        5,
    )
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(
            ObjectFilter::attached_self(),
            Who::Any,
            mtg_engine_core::mana::ManaCost::parse("{2}").unwrap(),
        )
        .or_planeswalkers(),
    ))
    .with_ability(Ability::Static(StaticAbility::cost_to_block(
        ObjectFilter::attached_self(),
        mtg_engine_core::mana::ManaCost::parse("{2}").unwrap(),
    )))
}
