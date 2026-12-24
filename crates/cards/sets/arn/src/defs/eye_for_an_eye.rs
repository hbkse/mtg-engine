use crate::ids::EYE_FOR_AN_EYE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Eye for an Eye: The next time a source of your choice would deal damage to you this turn, instead that source deals that much damage to you and Eye for an Eye deals that much damage to that source's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EYE_FOR_AN_EYE, "Eye for an Eye", "{W}{W}").spell(
        vec![],
        // Rule 614.1a.
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .next_time()
            .dealt_anyway()
            .then(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::EventAmount,
            })
            .from_chosen_source(ObjectFilter::permanent()),
    )
}
