use crate::helpers::*;
use crate::ids::ENCROACHING_DRAGONSTORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Encroaching Dragonstorm: When this enchantment enters, search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
// When a Dragon you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENCROACHING_DRAGONSTORM, "Encroaching Dragonstorm", "{3}{G}")
        .with_ability(
            Ability::when_enters(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(2),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            })
            .with_text("When this enchantment enters, search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle."),
        )
        .with_ability(dragonstorm_return())
}
