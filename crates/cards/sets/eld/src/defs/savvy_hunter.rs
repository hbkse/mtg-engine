use crate::helpers::*;
use crate::ids::SAVVY_HUNTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Savvy Hunter: Whenever this creature attacks or blocks, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Sacrifice two Foods: Draw a card.
pub fn card() -> CardDefinition {
    let food = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control());
    CardDefinition::creature(
        SAVVY_HUNTER,
        "Savvy Hunter",
        "{1}{B}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::create_tokens(token("eld", token_ids::FOOD), 1),
        )
        .with_text("Whenever this creature attacks or blocks, create a Food token."),
    )
    .with_ability(
        Ability::activated(vec![food(), food()], vec![], Effect::draw(1))
            .with_text("Sacrifice two Foods: Draw a card."),
    )
}
