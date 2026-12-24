use crate::ids::ALABASTER_HOST_INTERCESSOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Alabaster Host Intercessor: When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield.
// Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABASTER_HOST_INTERCESSOR,
        "Alabaster Host Intercessor",
        "{5}{W}",
        &["Phyrexian", "Samurai"],
        3,
        4,
    )
    // Rule 610.3.
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield."),
    )
    .with_ability(Ability::typecycling("Plains", "{2}"))
}
