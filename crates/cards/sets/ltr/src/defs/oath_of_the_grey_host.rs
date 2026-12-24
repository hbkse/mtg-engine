use crate::helpers::*;
use crate::ids::OATH_OF_THE_GREY_HOST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Oath of the Grey Host: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You and target opponent each create a Food token.
// II — Each opponent loses 3 life. Create a Treasure token.
// III — Create three tapped 1/1 white Spirit creature tokens with flying.
pub fn card() -> CardDefinition {
    let food =
        |player| Effect::create_tokens_for(player, token("ltr", token_ids::FOOD), Amount::Fixed(1));
    CardDefinition::saga(OATH_OF_THE_GREY_HOST, "Oath of the Grey Host", "{3}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    food(PlayerRef::Controller),
                    food(PlayerRef::Target(0)),
                ]),
            )
            .with_text("I — You and target opponent each create a Food token."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    lose(3, PlayerRef::EachOpponent),
                    Effect::create_tokens(token("ltr", token_ids::TREASURE), 1),
                ]),
            )
            .with_text("II — Each opponent loses 3 life. Create a Treasure token."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::create_tokens(token("ltr", token_ids::SPIRIT_1_1_WHITE_FLYING), 3)
                    .tokens_tapped(),
            )
            .with_text("III — Create three tapped 1/1 white Spirit creature tokens with flying."),
        )
}
