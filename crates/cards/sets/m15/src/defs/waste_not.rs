use crate::helpers::*;
use crate::ids::WASTE_NOT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Waste Not: Whenever an opponent discards a creature card, create a 2/2 black Zombie creature token.
// Whenever an opponent discards a land card, add {B}{B}.
// Whenever an opponent discards a noncreature, nonland card, draw a card.
pub fn card() -> CardDefinition {
    // Rule 701.9a: the discarded card, wherever it went.
    let discards =
        |card: ObjectFilter| Trigger::On(EventFilter::discarded(Who::Opponent).object(card));
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::enchantment(WASTE_NOT, "Waste Not", "{1}{B}")
        .with_ability(
            Ability::triggered(
                discards(any().with_type(Creature)),
                vec![],
                Effect::create_tokens(token("m20", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("Whenever an opponent discards a creature card, create a 2/2 black Zombie creature token."),
        )
        .with_ability(
            // Rule 605.1b: not a mana ability (it doesn't trigger from one),
            // so it uses the stack.
            Ability::triggered(
                discards(any().with_type(Land)),
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Black, ManaType::Black])),
            )
            .with_text("Whenever an opponent discards a land card, add {B}{B}."),
        )
        .with_ability(
            Ability::triggered(
                discards(any().not_type(Creature).not_type(Land)),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever an opponent discards a noncreature, nonland card, draw a card."),
        )
}
