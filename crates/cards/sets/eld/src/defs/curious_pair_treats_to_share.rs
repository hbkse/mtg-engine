use crate::helpers::*;
use crate::ids::CURIOUS_PAIR_TREATS_TO_SHARE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Curious Pair:
// // Treats to Share: Create a Food token. (Then exile this card. You may cast the creature later from exile. A Food token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURIOUS_PAIR_TREATS_TO_SHARE,
        "Curious Pair",
        "{1}{G}",
        &["Human", "Peasant"],
        1,
        3,
    )
    .with_adventure(
        CardDefinition::sorcery(CURIOUS_PAIR_TREATS_TO_SHARE, "Treats to Share", "{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(token("eld", token_ids::FOOD), 1),
            ),
    )
}
