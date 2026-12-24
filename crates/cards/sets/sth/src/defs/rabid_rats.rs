use crate::ids::RABID_RATS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rabid Rats: {T}: Target blocking creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RABID_RATS, "Rabid Rats", "{1}{B}", &["Rat"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
            Effect::pump(Objects::Target(0), -1, -1),
        )
        .with_text("{T}: Target blocking creature gets -1/-1 until end of turn."),
    )
}
