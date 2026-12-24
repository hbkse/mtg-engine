use crate::helpers::*;
use crate::ids::ICE_FLAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Ice Flan: When this creature enters, tap target artifact or creature an opponent controls. Put a stun counter on it.
// Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ICE_FLAN, "Ice Flan", "{4}{U}{U}", &["Elemental", "Ooze"], 5, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(artifact_or_creature().opponent_controls())],
                tap_and_stun(Objects::Target(0)),
            )
            .with_text("When this creature enters, tap target artifact or creature an opponent controls. Put a stun counter on it."),
        )
        .with_ability(Ability::typecycling("Island", "{2}"))
}
