use crate::ids::ASHEN_MONSTROSITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ashen Monstrosity: Haste
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHEN_MONSTROSITY,
        "Ashen Monstrosity",
        "{5}{R}{R}",
        &["Spirit"],
        7,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
