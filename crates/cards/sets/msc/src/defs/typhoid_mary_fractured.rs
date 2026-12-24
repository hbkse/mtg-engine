use crate::helpers::*;
use crate::ids::TYPHOID_MARY_FRACTURED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;

// Typhoid Mary, Fractured: Whenever Typhoid Mary attacks, choose one at random. If you discarded a card this turn, you choose one instead.
// • Mary — Create a Treasure token.
// • Typhoid Mary — Draw a card.
// • Bloody Mary — Each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    // Rules 700.2 / 700.2b: the mode is chosen as the ability is put on the
    // stack, at random or by you, so this is one ability in two halves of
    // which exactly one triggers.
    let attacks_while = |condition: Condition| {
        Ability::triggered_modal(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition,
            },
            None,
            vec![
                (vec![], Effect::create_tokens(token("msc", token_ids::TREASURE), 1)),
                (vec![], Effect::draw(1)),
                (vec![], drain(2)),
            ],
            false,
        )
        .with_text("Whenever Typhoid Mary attacks, choose one at random. If you discarded a card this turn, you choose one instead.")
    };
    let discarded = || Condition::happened_this_turn(EventFilter::discarded(Who::You));
    CardDefinition::creature(
        TYPHOID_MARY_FRACTURED,
        "Typhoid Mary, Fractured",
        "{1}{B}{R}",
        &["Mutant", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(attacks_while(Condition::Not(Box::new(discarded()))).modes_at_random())
    .with_ability(attacks_while(discarded()))
}
