use crate::ids::PSYCHOGENIC_PROBE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Psychogenic Probe: Whenever a spell or ability causes a player to shuffle their library, this artifact deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PSYCHOGENIC_PROBE, "Psychogenic Probe", "{2}")
.with_ability(Ability::triggered(Trigger::shuffles(Who::Any), vec![], Effect::damage(2, DamageTo::Players(PlayerRef::Triggering))).with_text("Whenever a spell or ability causes a player to shuffle their library, this artifact deals 2 damage to that player."))
}
