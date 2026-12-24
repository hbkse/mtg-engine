use crate::ids::CAULDRON_OF_SOULS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cauldron of Souls: {T}: Choose any number of target creatures. Each of those creatures gains persist until end of turn. (When it dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CAULDRON_OF_SOULS, "Cauldron of Souls", "{5}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature().any_number()],
            Effect::gain_ability(Objects::EachTarget, Ability::persist()),
        )
        .with_text("{T}: Choose any number of target creatures. Each of those creatures gains persist until end of turn."),
    )
}
