use crate::ids::ANABA_ANCESTOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Anaba Ancestor: {T}: Another target Minotaur creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANABA_ANCESTOR,
        "Anaba Ancestor",
        "{1}{R}",
        &["Minotaur", "Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Minotaur").other(),
            )],
            Effect::pump(Objects::Target(0), 1, 1),
        )
        .with_text("{T}: Another target Minotaur creature gets +1/+1 until end of turn."),
    )
}
