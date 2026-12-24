use crate::helpers::*;
use crate::ids::REDCAP_GUTTER_DWELLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil, PlayerRef, ResolutionCost};

// Redcap Gutter-Dweller: Menace. When this creature enters, create two 1/1 black Rat creature tokens with "This token can't block." At the beginning of your upkeep, you may sacrifice another creature. If you do, put a +1/+1 counter on this creature and exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REDCAP_GUTTER_DWELLER,
        "Redcap Gutter-Dweller",
        "{2}{R}{R}",
        &["Goblin", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(Ability::when_enters(Effect::create_tokens(
        token("fdn", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
        2,
    )).with_text("When this creature enters, create two 1/1 black Rat creature tokens with \"This token can't block.\""))
    .with_ability(Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            then: Some(Box::new(Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                may_play_top(1, None, PlayUntil::EndOfTurn),
            ]))),
            otherwise: None,
        },
    ).with_text("At the beginning of your upkeep, you may sacrifice another creature. If you do, put a +1/+1 counter on this creature and exile the top card of your library. You may play that card this turn."))
}
