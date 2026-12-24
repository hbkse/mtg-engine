use crate::ids::HURR_JACKAL;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hurr Jackal: {T}: Target creature can't be regenerated this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HURR_JACKAL, "Hurr Jackal", "{R}", &["Jackal"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeRegenerated),
        )
        .with_text("{T}: Target creature can't be regenerated this turn."),
    )
}
