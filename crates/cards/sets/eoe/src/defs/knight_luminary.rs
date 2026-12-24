use crate::helpers::*;
use crate::ids::KNIGHT_LUMINARY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Knight Luminary: When this creature enters, create a 1/1 white Human Soldier creature token.
// Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_LUMINARY,
        "Knight Luminary",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("eoe", token_ids::HUMAN_SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Human Soldier creature token."),
    )
    .with_ability(Ability::warp("{1}{W}"))
}
