use crate::helpers::*;
use crate::ids::JEDIT_OJANEN_OF_EFRAVA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Jedit Ojanen of Efrava: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
// Whenever Jedit Ojanen attacks or blocks, create a 2/2 green Cat Warrior creature token with forestwalk.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEDIT_OJANEN_OF_EFRAVA,
        "Jedit Ojanen of Efrava",
        "{3}{G}{G}{G}",
        &["Cat", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Forestwalk])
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
            Effect::create_tokens(token("dmu", token_ids::CAT_WARRIOR_2_2_GREEN), 1),
        )
        .with_text("Whenever Jedit Ojanen attacks or blocks, create a 2/2 green Cat Warrior creature token with forestwalk."),
    )
}
