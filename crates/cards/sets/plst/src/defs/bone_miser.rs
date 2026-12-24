use crate::helpers::*;
use crate::ids::BONE_MISER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Bone Miser: Whenever you discard a creature card, create a 2/2 black Zombie creature token.
// Whenever you discard a land card, add {B}{B}.
// Whenever you discard a noncreature, nonland card, draw a card.
pub fn card() -> CardDefinition {
    // Rule 701.9a: the discarded card, wherever it went.
    let discards = |card: ObjectFilter| Trigger::On(EventFilter::discarded(Who::You).object(card));
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        BONE_MISER,
        "Bone Miser",
        "{4}{B}",
        &["Zombie", "Wizard"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            discards(any().with_type(CardType::Creature)),
            vec![],
            Effect::create_tokens(token("c19", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text(
            "Whenever you discard a creature card, create a 2/2 black Zombie creature token.",
        ),
    )
    .with_ability(
        // Rule 605.1b: not a mana ability (it doesn't trigger from one), so
        // it uses the stack.
        Ability::triggered(
            discards(any().with_type(CardType::Land)),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black, ManaType::Black])),
        )
        .with_text("Whenever you discard a land card, add {B}{B}."),
    )
    .with_ability(
        Ability::triggered(
            discards(any().not_type(CardType::Creature).not_type(CardType::Land)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you discard a noncreature, nonland card, draw a card."),
    )
}
