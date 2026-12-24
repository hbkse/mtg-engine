use crate::helpers::*;
use crate::ids::EMBERMOUTH_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Embermouth Sentinel: When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top. If you control a Dragon, put that card onto the battlefield tapped instead.
pub fn card() -> CardDefinition {
    let search = |destination| Effect::Search {
        shuffle: true,
        filter: ObjectFilter::basic_land_card_in_library(),
        max: Amount::Fixed(1),
        together: vec![],
        destination,
    };
    CardDefinition::creature(
        EMBERMOUTH_SENTINEL,
        "Embermouth Sentinel",
        "{2}",
        &["Chimera"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::if_else(
                you_control_one(ObjectFilter::permanent().subtype("Dragon").you_control()),
                search(CardDestination::BattlefieldTapped),
                search(CardDestination::TopOfLibrary),
            )),
        })
        .with_text("When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top. If you control a Dragon, put that card onto the battlefield tapped instead."),
    )
}
