use crate::helpers::*;
use crate::ids::CAUSTIC_EXHALE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Caustic Exhale: As an additional cost to cast this spell, behold a Dragon or pay {1}. (To behold a Dragon, choose a Dragon you control or reveal a Dragon card from your hand.)
// Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAUSTIC_EXHALE, "Caustic Exhale", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::BeholdOrPay {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
            mana: cost("{1}"),
        }))
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, -3))
}
