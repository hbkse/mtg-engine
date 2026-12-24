use crate::helpers::*;
use crate::ids::TERMINATION_FACILITATOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Termination Facilitator: {T}: Put a bounty counter on target creature or planeswalker. Activate only as a sorcery.
// Whenever a creature or planeswalker an opponent controls with a bounty counter on it is dealt damage, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TERMINATION_FACILITATOR, "Termination Facilitator", "{1}{B}", &["Human", "Assassin"], 1, 3)
        .with_ability(Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::object(creature_or_planeswalker())],
            put_counters(Objects::Target(0), named("bounty"), 1),
        ).with_text("{T}: Put a bounty counter on target creature or planeswalker. Activate only as a sorcery."))
        .with_ability(Ability::triggered(
            Trigger::dealt_damage(creature_or_planeswalker().opponent_controls().with_counter(named("bounty"))),
            vec![],
            Effect::Destroy(Objects::Triggering),
        ).with_text("Whenever a creature or planeswalker an opponent controls with a bounty counter on it is dealt damage, destroy it."))
}
