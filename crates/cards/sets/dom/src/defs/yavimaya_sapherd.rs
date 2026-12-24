use crate::helpers::*;
use crate::ids::YAVIMAYA_SAPHERD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Yavimaya Sapherd: When this creature enters, create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAVIMAYA_SAPHERD,
        "Yavimaya Sapherd",
        "{2}{G}",
        &["Fungus"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("dom", token_ids::SAPROLING), 1))
            .with_text("When this creature enters, create a 1/1 green Saproling creature token."),
    )
}
