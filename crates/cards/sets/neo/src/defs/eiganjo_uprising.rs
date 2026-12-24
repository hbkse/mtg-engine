use crate::helpers::*;
use crate::ids::EIGANJO_UPRISING;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Eiganjo Uprising: Create X 2/2 white Samurai creature tokens with vigilance. They gain menace and haste until end of turn.
// Each opponent creates X minus one 2/2 white Samurai creature tokens with vigilance.
pub fn card() -> CardDefinition {
    let samurai = || token("neo", token_ids::SAMURAI_2_2_WHITE_VIGILANCE);
    CardDefinition::sorcery(EIGANJO_UPRISING, "Eiganjo Uprising", "{X}{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(PlayerRef::Controller, samurai(), Amount::X).named("created"),
            // The tokens just created.
            Effect::gain_keyword(Objects::named("created"), Keyword::Menace),
            Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
            Effect::create_tokens_for(
                PlayerRef::EachOpponent,
                samurai(),
                Amount::Plus(Box::new(Amount::X), -1),
            ),
        ]),
    )
}
