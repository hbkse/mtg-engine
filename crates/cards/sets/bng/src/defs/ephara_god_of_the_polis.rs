use crate::helpers::*;
use crate::ids::EPHARA_GOD_OF_THE_POLIS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::turn::Step;

// Ephara, God of the Polis: Indestructible
// As long as your devotion to white and blue is less than seven, Ephara isn't a creature.
// At the beginning of each upkeep, if you had another creature enter the battlefield under your control last turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EPHARA_GOD_OF_THE_POLIS,
        "Ephara, God of the Polis",
        "{2}{W}{U}",
        &["God"],
        6,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::White, Color::Blue], 7))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            Condition::Happened {
                event: EventFilter::enters(creatures_you_control().other()),
                window: Window::LastTurn,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of each upkeep, if you had another creature enter the battlefield under your control last turn, draw a card."),
    )
}
