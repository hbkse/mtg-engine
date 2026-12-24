use crate::helpers::*;
use crate::ids::BLIGHT_HERDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blight Herder: When you cast this spell, you may put two cards your opponents own from exile into their owners' graveyards. If you do, create three 1/1 colorless Eldrazi Scion creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLIGHT_HERDER, "Blight Herder", "{5}", &["Eldrazi", "Processor"], 4, 5)
        // Rules 118.12 / 118.3: "you may put ... If you do".
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::if_you_put_into_graveyard(opponent_card_in_exile(), 2, Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 3)),
            )
            .with_text("When you cast this spell, you may put two cards your opponents own from exile into their owners' graveyards. If you do, create three 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\""),
        )
}
