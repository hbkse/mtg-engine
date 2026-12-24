use crate::ids::WRAITH_VICIOUS_VIGILANTE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Wraith, Vicious Vigilante: Double strike
// Fear Gas — Wraith can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRAITH_VICIOUS_VIGILANTE,
        "Wraith, Vicious Vigilante",
        "{1}{W}{U}",
        &["Human", "Detective", "Hero"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
