use crate::helpers::*;
use crate::ids::BRUSHFIRE_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Brushfire Elemental: Haste
// This creature can't be blocked by creatures with power 2 or less.
// Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUSHFIRE_ELEMENTAL,
        "Brushfire Elemental",
        "{R}{G}",
        &["Elemental"],
        1,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2)).with_text(
            "Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.",
        ),
    )
}
