use crate::helpers::*;
use crate::ids::SELLER_OF_SONGBIRDS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Seller of Songbirds: When this creature enters, create a 1/1 white Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELLER_OF_SONGBIRDS,
        "Seller of Songbirds",
        "{2}{W}",
        &["Human"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("rtr", token_ids::BIRD_1_1_WHITE),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 white Bird creature token with flying.",
        ),
    )
}
