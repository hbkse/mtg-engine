use crate::helpers::*;
use crate::ids::RUIN_PROCESSOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ruin Processor: When you cast this spell, you may put a card an opponent owns from exile into that player's graveyard. If you do, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUIN_PROCESSOR, "Ruin Processor", "{7}", &["Eldrazi", "Processor"], 7, 8)
        // Rules 118.12 / 118.3: "you may put ... If you do".
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::if_you_put_into_graveyard(opponent_card_in_exile(), 1, Effect::gain_life(5)),
            )
            .with_text("When you cast this spell, you may put a card an opponent owns from exile into that player's graveyard. If you do, you gain 5 life."),
        )
}
