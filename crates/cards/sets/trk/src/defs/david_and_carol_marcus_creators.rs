use crate::helpers::*;
use crate::ids::DAVID_AND_CAROL_MARCUS_CREATORS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// David and Carol Marcus, Creators: When David and Carol Marcus enter, create a tapped Planet land token named New Planet with "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAVID_AND_CAROL_MARCUS_CREATORS,
        "David and Carol Marcus, Creators",
        "{2}{G}",
        &["Human", "Scientist"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(
            Effect::create_tokens(token("trk", token_ids::NEW_PLANET), 1).tapped(),
        )
        .with_text("When David and Carol Marcus enter, create a tapped Planet land token named New Planet with \"{T}: Add one mana of any color.\""),
    )
}
