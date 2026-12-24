use crate::helpers::*;
use crate::ids::THE_PRYDWEN_STEEL_FLAGSHIP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// The Prydwen, Steel Flagship: Flying
// Whenever another nontoken artifact you control enters, create a 2/2 white Human Knight creature token with "This token gets +2/+2 as long as an artifact entered the battlefield under your control this turn."
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_PRYDWEN_STEEL_FLAGSHIP, "The Prydwen, Steel Flagship", "{4}{W}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .token(false)
                        .you_control()
                        .other(),
                ),
                vec![],
                Effect::create_tokens(token("pip", token_ids::HUMAN_KNIGHT_2_2_WHITE), 1),
            )
            .with_text("Whenever another nontoken artifact you control enters, create a 2/2 white Human Knight creature token with \"This token gets +2/+2 as long as an artifact entered the battlefield under your control this turn.\""),
        )
        .with_ability(Ability::crew(2))
}
