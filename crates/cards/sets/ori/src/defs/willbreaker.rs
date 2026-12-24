use crate::ids::WILLBREAKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Willbreaker: Whenever a creature an opponent controls becomes the target of a spell or ability you control, gain control of that creature for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILLBREAKER,
        "Willbreaker",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::creature().opponent_controls(), Who::You),
            vec![],
            // Rules 611.2b / 613.1b.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::GainControl {
                    what: Objects::TriggeringOther,
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("Whenever a creature an opponent controls becomes the target of a spell or ability you control, gain control of that creature for as long as you control this creature."),
    )
}
