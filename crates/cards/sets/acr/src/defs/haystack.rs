use crate::helpers::*;
use crate::ids::HAYSTACK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Haystack: {2}, {T}: Target creature you control phases out. (Treat it and anything attached to it as though they don't exist until your next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HAYSTACK, "Haystack", "{1}{W}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            Effect::phase_out(Objects::Target(0)),
        )
        .with_text("{2}, {T}: Target creature you control phases out."),
    )
}
