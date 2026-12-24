use crate::helpers::*;
use crate::ids::THRAGTUSK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thragtusk: When this creature enters, you gain 5 life.
// When this creature leaves the battlefield, create a 3/3 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THRAGTUSK, "Thragtusk", "{4}{G}", &["Beast"], 5, 3)
        .with_ability(
            Ability::when_enters(Effect::gain_life(5))
                .with_text("When this creature enters, you gain 5 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::create_tokens(token("m13", token_ids::BEAST_3_3_GREEN), 1),
            )
            .with_text(
                "When this creature leaves the battlefield, create a 3/3 green Beast creature token.",
            ),
        )
}
