use crate::helpers::*;
use crate::ids::SPINESEEKER_CENTIPEDE;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Spineseeker Centipede: When this creature enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// Delirium — This creature gets +1/+2 and has vigilance as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINESEEKER_CENTIPEDE,
        "Spineseeker Centipede",
        "{2}{G}",
        &["Insect"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Search {
            shuffle: true,
            filter: ObjectFilter::basic_land_card_in_library(),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::Hand,
        })
        .with_text("When this creature enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Vigilance)),
        },
    ))
}
