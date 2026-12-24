use crate::helpers::*;
use crate::ids::BLOOD_SCRIVENER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Blood Scrivener: If you would draw a card while you have no cards in hand, instead you draw two cards and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_SCRIVENER,
        "Blood Scrivener",
        "{1}{B}",
        &["Zombie", "Wizard"],
        2,
        1,
    )
    // Rule 614.11: a replacement of a draw.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().you_control()),
                n: 1,
            }))),
            already_drawn: 0,
        },
        instead: Instead::Effect(Box::new(Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
            lose(1, PlayerRef::Controller),
        ]))),
    }))
}
