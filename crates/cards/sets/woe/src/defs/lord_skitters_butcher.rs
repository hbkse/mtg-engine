use crate::helpers::*;
use crate::ids::LORD_SKITTERS_BUTCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Lord Skitter's Butcher: When this creature enters, choose one —
// • Create a 1/1 black Rat creature token with "This token can't block."
// • You may sacrifice another creature. If you do, scry 2, then draw a card.
// • Creatures you control gain menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_SKITTERS_BUTCHER,
        "Lord Skitter's Butcher",
        "{2}{B}",
        &["Rat", "Peasant"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(
                        token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                        1,
                    ),
                ),
                (
                    vec![],
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Sacrifice {
                            filter: creatures_you_control().other(),
                        },
                        then: Some(Box::new(Effect::seq(vec![Effect::scry(2), Effect::draw(1)]))),
                        otherwise: None,
                    },
                ),
                (
                    vec![],
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Menace),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Create a 1/1 black Rat creature token with \"This token can't block.\"\n• You may sacrifice another creature. If you do, scry 2, then draw a card.\n• Creatures you control gain menace until end of turn."),
    )
}
