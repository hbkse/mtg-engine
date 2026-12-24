use crate::ids::UNDYING_EVIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Undying Evil: Target creature gains undying until end of turn. (When it dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNDYING_EVIL, "Undying Evil", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_ability(Objects::Target(0), Ability::undying()),
    )
}
