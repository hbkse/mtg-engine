use crate::helpers::*;
use crate::ids::ELDER_GARGAROTH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Elder Gargaroth: Reach, vigilance, trample
// Whenever this creature attacks or blocks, choose one —
// • Create a 3/3 green Beast creature token.
// • You gain 3 life.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDER_GARGAROTH,
        "Elder Gargaroth",
        "{3}{G}{G}",
        &["Beast"],
        6,
        6,
    )
    .with_keywords(&[Reach, Vigilance, Trample])
    .with_ability(
        Ability::triggered_modal(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("m21", token_ids::BEAST_3_3_GREEN), 1),
                ),
                (vec![], Effect::gain_life(3)),
                (vec![], Effect::draw(1)),
            ],
            false,
        )
        .with_text("Whenever this creature attacks or blocks, choose one —\n• Create a 3/3 green Beast creature token.\n• You gain 3 life.\n• Draw a card."),
    )
}
