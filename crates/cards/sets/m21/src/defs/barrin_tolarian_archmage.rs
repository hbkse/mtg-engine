use crate::helpers::*;
use crate::ids::BARRIN_TOLARIAN_ARCHMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Barrin, Tolarian Archmage: When Barrin enters, return up to one other target creature or planeswalker to its owner's hand.
// At the beginning of your end step, if a permanent was put into your hand from the battlefield this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARRIN_TOLARIAN_ARCHMAGE,
        "Barrin, Tolarian Archmage",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_planeswalker().other()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Barrin enters, return up to one other target creature or planeswalker to its owner's hand."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause. Rule 400.3: a card goes to
        // its owner's hand, so "your hand" is a permanent you own (judged as
        // it last existed on the battlefield, 603.10a).
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::happened_this_turn(
                EventFilter::new(EventKind::ZoneChange)
                    .object(ObjectFilter::permanent().you_own())
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Hand),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of your end step, if a permanent was put into your hand from the battlefield this turn, draw a card."),
    )
}
