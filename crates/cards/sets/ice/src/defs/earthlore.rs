use crate::helpers::ice_age::tap_enchanted;
use crate::ids::EARTHLORE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Earthlore: Enchant land you control
// Tap enchanted land: Target blocking creature gets +1/+2 until end of turn. Activate only if enchanted land is untapped.
pub fn card() -> CardDefinition {
    CardDefinition::aura(EARTHLORE,"Earthlore","{G}",ObjectFilter::permanent().with_type(CardType::Land).you_control())
.with_ability(tap_enchanted(vec![TargetSpec::object(ObjectFilter::creature().is_blocking())], Effect::pump(Objects::Target(0), 1, 2)).with_text("Tap enchanted land: Target blocking creature gets +1/+2 until end of turn. Activate only if enchanted land is untapped."))
}
