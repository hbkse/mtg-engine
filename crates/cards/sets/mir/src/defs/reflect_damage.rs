use crate::ids::REFLECT_DAMAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Reflect Damage: The next time a source of your choice would deal damage this turn, that damage is dealt to that source's controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REFLECT_DAMAGE, "Reflect Damage", "{3}{R}{W}").spell(
        vec![],
        DamageShield {
            any_recipient: true,
            ..DamageShield::to(DamageTo::Several(vec![]))
        }
        .next_time()
        .redirect_to(DamageTo::ItsController)
        .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
    )
}
