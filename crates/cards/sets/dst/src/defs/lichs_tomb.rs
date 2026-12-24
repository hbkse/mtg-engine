use crate::ids::LICHS_TOMB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Lich's Tomb: You don't lose the game for having 0 or less life.
// Whenever you lose life, sacrifice a permanent for each 1 life you lost. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LICHS_TOMB, "Lich's Tomb", "{4}")
.with_ability(Ability::Static(StaticAbility::NoLossForZeroLife))
.with_ability(Ability::triggered(Trigger::loses_life(Who::You), vec![], Effect::PlayerSacrifices { player: PlayerRef::Controller, filter: ObjectFilter::permanent(), count: Amount::EventAmount }).with_text("Whenever you lose life, sacrifice a permanent for each 1 life you lost. (Damage causes loss of life.)"))
}
