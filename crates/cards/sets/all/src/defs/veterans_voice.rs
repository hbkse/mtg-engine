use crate::helpers::ice_age::tap_enchanted;
use crate::ids::VETERANS_VOICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Veteran's Voice: Enchant creature you control
// Tap enchanted creature: Target creature other than the creature tapped this way gets +2/+1 until end of turn. Activate only if enchanted creature is untapped.
pub fn card() -> CardDefinition {
    CardDefinition::aura(VETERANS_VOICE,"Veteran's Voice","{R}",ObjectFilter::creature().you_control())
.with_ability(tap_enchanted(vec![TargetSpec::object(ObjectFilter::creature().except(ObjectFilter::attached()))], Effect::pump(Objects::Target(0), 2, 1)).with_text("Tap enchanted creature: Target creature other than the creature tapped this way gets +2/+1 until end of turn. Activate only if enchanted creature is untapped."))
}
