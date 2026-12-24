use crate::helpers::*;
use crate::ids::WORLDSPINE_WURM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Worldspine Wurm: Trample
// When this creature dies, create three 5/5 green Wurm creature tokens with trample.
// When Worldspine Wurm is put into a graveyard from anywhere, shuffle it into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORLDSPINE_WURM,
        "Worldspine Wurm",
        "{8}{G}{G}{G}",
        &["Wurm"],
        15,
        15,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("rtr", token_ids::WURM_5_5_GREEN_TRAMPLE),
            3,
        ))
        .with_text("When this creature dies, create three 5/5 green Wurm creature tokens with trample."),
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Any),
            None,
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("When Worldspine Wurm is put into a graveyard from anywhere, shuffle it into its owner's library."),
    )
}
