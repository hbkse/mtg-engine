use crate::ids::OUTCASTER_GREENBLADE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Outcaster Greenblade: When this creature enters, search your library for a basic land card or a Desert card, reveal it, put it into your hand, then shuffle.
// This creature gets +1/+1 for each Desert you control.
pub fn card() -> CardDefinition {
    let deserts = || {
        crate::helpers::count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .subtype("Desert")
                .you_control(),
        )
    };
    CardDefinition::creature(
        OUTCASTER_GREENBLADE,
        "Outcaster Greenblade",
        "{2}{G}",
        &["Human", "Mercenary"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::basic_land_card_in_library(),
                ObjectFilter::card_in_library()
                    .with_type(CardType::Land)
                    .subtype("Desert"),
            ]),
            1,
            CardDestination::Hand,
        ))
        .with_text("When this creature enters, search your library for a basic land card or a Desert card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: deserts(),
        toughness: deserts(),
    }))
}
