use crate::ids::PROWLING_NIGHTSTALKER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Prowling Nightstalker: This creature can't be blocked except by black creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROWLING_NIGHTSTALKER,
        "Prowling Nightstalker",
        "{3}{B}",
        &["Nightstalker"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().not_color(Color::Black)),
    }))
}
