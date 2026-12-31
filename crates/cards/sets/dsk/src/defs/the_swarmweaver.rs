use crate::helpers::*;
use crate::ids::THE_SWARMWEAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// The Swarmweaver: When The Swarmweaver enters, create two 1/1 black and green Insect creature tokens with flying.
// Delirium — As long as there are four or more card types among cards in your graveyard, Insects and Spiders you control get +1/+1 and have deathtouch.
pub fn card() -> CardDefinition {
    let insects_and_spiders = || {
        ObjectFilter::permanent()
            .subtype("Insect")
            .subtype("Spider")
            .you_control()
    };
    CardDefinition::creature(
        THE_SWARMWEAVER,
        "The Swarmweaver",
        "{2}{B}{G}",
        &["Scarecrow"],
        2,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("dsk", token_ids::INSECT_1_1_BLACK_GREEN_FLYING),
            2,
        ))
        .with_text("When The Swarmweaver enters, create two 1/1 black and green Insect creature tokens with flying."),
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: insects_and_spiders(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: insects_and_spiders(),
            ability: Box::new(Ability::Keyword(Deathtouch)),
        },
    ))
}
