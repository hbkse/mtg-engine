use crate::helpers::*;
use crate::ids::VRASKAS_FINISHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Vraska's Finisher: When this creature enters, destroy target creature or planeswalker an opponent controls that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VRASKAS_FINISHER, "Vraska's Finisher", "{2}{B}", &["Gorgon", "Assassin"], 3, 2).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                creature_or_planeswalker()
                    .opponent_controls()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature or planeswalker an opponent controls that was dealt damage this turn."),
    )
}
