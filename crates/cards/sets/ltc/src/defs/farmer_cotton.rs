use crate::helpers::*;
use crate::ids::FARMER_COTTON;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Farmer Cotton: When this creature enters, create X 1/1 white Halfling creature tokens and X Food tokens. (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    let x_tokens = |what: CardDefinition| {
        // Rule 107.3m: the X chosen as it was cast.
        Effect::create_tokens_for(PlayerRef::Controller, what, Amount::X)
    };
    CardDefinition::creature(FARMER_COTTON, "Farmer Cotton", "{X}{G}{W}", &["Halfling", "Peasant"], 1, 1)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::create_together(vec![
                x_tokens(token("ltc", token_ids::HALFLING)),
                x_tokens(token("ltc", token_ids::FOOD)),
            ]))
            .with_text("When this creature enters, create X 1/1 white Halfling creature tokens and X Food tokens."),
        )
}
