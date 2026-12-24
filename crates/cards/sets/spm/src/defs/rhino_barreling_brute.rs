use crate::ids::RHINO_BARRELING_BRUTE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Rhino, Barreling Brute: Vigilance, trample, haste
// Whenever Rhino attacks, if you've cast a spell with mana value 4 or greater this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHINO_BARRELING_BRUTE,
        "Rhino, Barreling Brute",
        "{3}{R}{R}{G}{G}",
        &["Human", "Villain"],
        6,
        7,
    )
    .legendary()
    .with_keywords(&[Vigilance, Trample, Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Happened {
                event: EventFilter::new(EventKind::SpellCast)
                    .by(Who::You)
                    .object(ObjectFilter::spell().min_mana_value(4)),
                window: Window::ThisTurn,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Rhino attacks, if you've cast a spell with mana value 4 or greater this turn, draw a card."),
    )
}
