use crate::ids::MANGARA_THE_DIPLOMAT;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Mangara, the Diplomat: Lifelink
// Whenever an opponent attacks with creatures, if two or more of those creatures are attacking you and/or planeswalkers you control, draw a card.
// Whenever an opponent casts their second spell each turn, draw a card.
pub fn card() -> CardDefinition {
    // The opponent's attack declaration, with two or more of its attackers
    // attacking you or a planeswalker you control.
    let attack = || {
        EventFilter::attacked(Who::Opponent).with(EventPredicate::ObjectsAtLeast {
            filter: ObjectFilter::creature().attacking_you_or_your_planeswalker(),
            n: 2,
        })
    };
    CardDefinition::creature(
        MANGARA_THE_DIPLOMAT,
        "Mangara, the Diplomat",
        "{3}{W}",
        &["Human", "Cleric"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        // Rule 603.4: an intervening "if", checked again on resolution
        // against the same declaration (this combat's).
        Ability::triggered_if(
            Trigger::On(attack()),
            Condition::Happened {
                event: attack(),
                window: Window::ThisCombat,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an opponent attacks with creatures, if two or more of those creatures are attacking you and/or planeswalkers you control, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Opponent, ObjectFilter::spell(), 2),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an opponent casts their second spell each turn, draw a card."),
    )
}
