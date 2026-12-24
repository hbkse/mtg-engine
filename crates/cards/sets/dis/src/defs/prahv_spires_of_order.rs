use crate::helpers::*;
use crate::ids::PRAHV_SPIRES_OF_ORDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Prahv, Spires of Order: {T}: Add {C}.
// {4}{W}{U}, {T}: Prevent all damage a source of your choice would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(PRAHV_SPIRES_OF_ORDER, "Prahv, Spires of Order")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{W}{U}"), Cost::Tap],
                vec![],
                // Rules 609.7a, 615.1: the source is chosen as it resolves.
                DamageShield::dealt_by(Objects::named("source"))
                    .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
            )
            .with_text(
                "{4}{W}{U}, {T}: Prevent all damage a source of your choice would deal this turn.",
            ),
        )
}
