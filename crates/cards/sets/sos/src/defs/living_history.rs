use crate::helpers::*;
use crate::ids::LIVING_HISTORY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Living History: When this enchantment enters, create a 2/2 red and white Spirit creature token.
// Whenever you attack, if a card left your graveyard this turn, target attacking creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIVING_HISTORY, "Living History", "{1}{R}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("sos", token_ids::SPIRIT_2_2_WHITE_RED), 1))
                .with_text("When this enchantment enters, create a 2/2 red and white Spirit creature token."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::attack(Who::You, 1),
                card_left_your_graveyard_this_turn(),
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::pump(0, 2, 0),
            )
            .with_text("Whenever you attack, if a card left your graveyard this turn, target attacking creature gets +2/+0 until end of turn."),
        )
}
