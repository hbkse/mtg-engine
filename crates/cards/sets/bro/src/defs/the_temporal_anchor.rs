use crate::ids::THE_TEMPORAL_ANCHOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// The Temporal Anchor: At the beginning of your upkeep, scry 2.
// Whenever you choose to put one or more cards on the bottom of your library while scrying, exile that many cards from the bottom of your library.
// During your turn, you may play cards exiled with The Temporal Anchor.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_TEMPORAL_ANCHOR, "The Temporal Anchor", "{3}{U}{U}{U}")
        .legendary()
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::scry(2))
                .with_text("At the beginning of your upkeep, scry 2."),
        )
        // Rule 607.2a: exiled "with" the Anchor for its last ability.
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::scried_to_bottom(Who::You)),
                vec![],
                Effect::ExileWithSource(Objects::BottomOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::EventAmount),
                }),
            )
            .with_text("Whenever you choose to put one or more cards on the bottom of your library while scrying, exile that many cards from the bottom of your library."),
        )
        // Rule 601.3 (its ruling: normal timing and costs).
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_exile().exiled_with_source(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: Some(Condition::YourTurn),
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
}
