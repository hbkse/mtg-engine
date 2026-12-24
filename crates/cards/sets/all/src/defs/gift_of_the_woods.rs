use crate::ids::GIFT_OF_THE_WOODS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gift of the Woods: Enchant creature
// Whenever enchanted creature blocks or becomes blocked, it gets +0/+3 until end of turn and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GIFT_OF_THE_WOODS,"Gift of the Woods","{G}",ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::Blocks { what: ObjectFilter::attached(), each_creature: false, blocked: None }, Trigger::BecomesBlocked { what: ObjectFilter::attached(), each_creature: false, by: None }]), vec![], Effect::seq(vec![Effect::pump(Objects::Triggering, 0, 3), Effect::gain_life(1)])).with_text("Whenever enchanted creature blocks or becomes blocked, it gets +0/+3 until end of turn and you gain 1 life."))
}
