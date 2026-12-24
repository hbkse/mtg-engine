use crate::ids::PAY_NO_HEED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Pay No Heed: Prevent all damage a source of your choice would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PAY_NO_HEED, "Pay No Heed", "{W}").spell(
        vec![],
        // Rule 609.7a: the source is chosen as the spell resolves.
        DamageShield::dealt_by(Objects::named("source"))
            .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
    )
}
