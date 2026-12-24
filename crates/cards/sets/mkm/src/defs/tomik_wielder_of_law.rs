use crate::helpers::*;
use crate::ids::TOMIK_WIELDER_OF_LAW;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Tomik, Wielder of Law: Affinity for planeswalkers (This spell costs {1} less to cast for each planeswalker you control.)
// Flying, vigilance
// Whenever an opponent attacks with creatures, if two or more of those creatures are attacking you and/or planeswalkers you control, that opponent loses 3 life and you draw a card.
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
        TOMIK_WIELDER_OF_LAW,
        "Tomik, Wielder of Law",
        "{1}{W}{B}",
        &["Human", "Advisor"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Affinity(planeswalkers_you_control()))
    .with_keywords(&[Flying, Vigilance])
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
            // Two players: the attacking opponent is each opponent.
            Effect::seq(vec![lose(3, mtg_engine_core::effect::PlayerRef::EachOpponent), Effect::draw(1)]),
        )
        .with_text("Whenever an opponent attacks with creatures, if two or more of those creatures are attacking you and/or planeswalkers you control, that opponent loses 3 life and you draw a card."),
    )
}
