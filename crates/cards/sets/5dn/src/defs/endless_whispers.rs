use crate::helpers::*;
use crate::ids::ENDLESS_WHISPERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Endless Whispers: Each creature has "When this creature dies, choose target opponent. That player puts this card from its owner's graveyard onto the battlefield under their control at the beginning of the next end step."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENDLESS_WHISPERS, "Endless Whispers", "{2}{B}{B}")
.with_ability(have(ObjectFilter::creature(), Ability::triggered(Trigger::this_dies(), vec![TargetSpec::opponent()], at_next_end_step(Effect::PutOntoBattlefield { what: Objects::This, owner_controls: false, under: Some(PlayerRef::Target(0)), attached_to: None, tapped: false, counters: vec![] })).with_text("When this creature dies, choose target opponent. That player puts this card from its owner's graveyard onto the battlefield under their control at the beginning of the next end step.")))
}
