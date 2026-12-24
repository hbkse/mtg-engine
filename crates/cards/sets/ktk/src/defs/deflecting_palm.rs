use crate::ids::DEFLECTING_PALM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Deflecting Palm: The next time a source of your choice would deal damage to you this turn, prevent that damage. If damage is prevented this way, Deflecting Palm deals that much damage to that source's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFLECTING_PALM, "Deflecting Palm", "{R}{W}").spell(
        vec![],
        // Rule 615.5.
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .next_time()
            .then(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::EventAmount,
            })
            .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
    )
}
