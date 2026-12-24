use crate::ids::FRACTURED_LOYALTY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;

// Fractured Loyalty: Enchant creature
// Whenever enchanted creature becomes the target of a spell or ability, that spell or ability's controller gains control of that creature. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(FRACTURED_LOYALTY, "Fractured Loyalty", "{1}{R}", ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::targeted(ObjectFilter::attached(), Who::Any), vec![], Effect::GainControl { what: Objects::TriggeringOther, player: PlayerRef::ControllerOf(That::Triggering), until_end_of_turn: false }).with_text("Whenever enchanted creature becomes the target of a spell or ability, that spell or ability's controller gains control of that creature. (This effect lasts indefinitely.)"))
}
