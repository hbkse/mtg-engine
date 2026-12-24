use crate::helpers::*;
use crate::ids::SPIRIT_OF_THE_ALDERGARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Spirit of the Aldergard: When this creature enters, search your library for a snow land card, reveal it, put it into your hand, then shuffle.
// This creature gets +1/+0 for each other snow permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRIT_OF_THE_ALDERGARD,
        "Spirit of the Aldergard",
        "{3}{G}",
        &["Bear", "Spirit"],
        0,
        4,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::card_in_library()
                .with_type(CardType::Land)
                .supertype(Supertype::Snow),
            1,
            CardDestination::Hand,
        ))
        .with_text("When this creature enters, search your library for a snow land card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            ObjectFilter::permanent()
                .supertype(Supertype::Snow)
                .you_control()
                .other(),
        ),
        toughness: Amount::Fixed(0),
    }))
}
