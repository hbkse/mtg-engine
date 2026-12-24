use crate::ids::ARCANISTS_OWL;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Arcanist's Owl: Flying
// When this creature enters, look at the top four cards of your library. You may reveal an artifact or enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCANISTS_OWL,
        "Arcanist's Owl",
        "{W/U}{W/U}{W/U}{W/U}",
        &["Bird"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Artifact)
                .with_type(CardType::Enchantment),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top four cards of your library. You may reveal an artifact or enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
