use crate::helpers::*;
use crate::ids::SCION_OF_VITU_GHAZI;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Scion of Vitu-Ghazi: When this creature enters, if you cast it from your hand, create a 1/1 white Bird creature token with flying, then populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_VITU_GHAZI,
        "Scion of Vitu-Ghazi",
        "{3}{W}{W}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            mtg_engine_core::ability::Trigger::this_enters(),
            Condition::CastFromHand,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("dgm", token_ids::BIRD_1_1_WHITE), 1),
                Effect::populate(),
            ]),
        )
        .with_text("When this creature enters, if you cast it from your hand, create a 1/1 white Bird creature token with flying, then populate."),
    )
}
