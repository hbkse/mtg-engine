use crate::helpers::*;
use crate::ids::THE_CHIEF_WARG;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// The Chief Warg: Menace (This creature can't be blocked except by two or more creatures.)
// Ferocious — Whenever you attack while you control a creature with power 4 or greater, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_CHIEF_WARG,
        "The Chief Warg",
        "{2}{B}{G}",
        &["Wolf"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            // Rule 603.2: "while" is checked as the event happens.
            Trigger::While {
                trigger: Box::new(Trigger::attack(Who::You, 1)),
                condition: ferocious(),
            },
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Ferocious — Whenever you attack while you control a creature with power 4 or greater, you draw a card and lose 1 life."),
    )
}
