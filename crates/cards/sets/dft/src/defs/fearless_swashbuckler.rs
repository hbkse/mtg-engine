use crate::helpers::*;
use crate::ids::FEARLESS_SWASHBUCKLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Fearless Swashbuckler: Haste
// Vehicles you control have haste.
// Whenever you attack, if a Pirate and a Vehicle attacked this combat, draw three cards, then discard two cards.
pub fn card() -> CardDefinition {
    // An attack declaration with an attacker of this subtype among them.
    let attacked_with = |subtype: &str| {
        EventFilter::attacked(Who::You).with(EventPredicate::ObjectsAtLeast {
            filter: ObjectFilter::creature().subtype(subtype),
            n: 1,
        })
    };
    CardDefinition::creature(
        FEARLESS_SWASHBUCKLER,
        "Fearless Swashbuckler",
        "{1}{U}{R}",
        &["Fish", "Pirate"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Vehicle").you_control(),
        Keyword::Haste,
    ))
    .with_ability(
        // Rule 603.4: an intervening "if", checked again on resolution.
        Ability::triggered_if(
            Trigger::attack(Who::You, 1),
            Condition::All(vec![
                Condition::Happened {
                    event: attacked_with("Pirate"),
                    window: Window::ThisCombat,
                },
                Condition::Happened {
                    event: attacked_with("Vehicle"),
                    window: Window::ThisCombat,
                },
            ]),
            vec![],
            Effect::seq(vec![Effect::draw(3), discard(2)]),
        )
        .with_text("Whenever you attack, if a Pirate and a Vehicle attacked this combat, draw three cards, then discard two cards."),
    )
}
