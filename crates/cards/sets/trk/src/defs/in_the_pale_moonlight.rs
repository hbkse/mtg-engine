use crate::helpers::*;
use crate::ids::IN_THE_PALE_MOONLIGHT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// In the Pale Moonlight: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Each opponent sacrifices a nontoken creature of their choice.
// II — Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// III — You may sacrifice an artifact or creature. If you do, create two 2/2 black Romulan creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::saga(IN_THE_PALE_MOONLIGHT, "In the Pale Moonlight", "{3}{B}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature().token(false),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("I — Each opponent sacrifices a nontoken creature of their choice."),
        )
        .with_ability(
            Ability::chapter(&[2], vec![], Effect::investigate()).with_text(
                "II — Investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
            ),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: artifact_or_creature().you_control(),
                    },
                    then: Some(Box::new(Effect::create_tokens(
                        token("trk", token_ids::ROMULAN),
                        2,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("III — You may sacrifice an artifact or creature. If you do, create two 2/2 black Romulan creature tokens."),
        )
}
