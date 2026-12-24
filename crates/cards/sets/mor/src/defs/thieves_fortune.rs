use crate::ids::THIEVES_FORTUNE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Thieves' Fortune: Prowl {U} (You may cast this for its prowl cost if you dealt combat damage to a player this turn with a Rogue.)
// Look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THIEVES_FORTUNE, "Thieves' Fortune", "{2}{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Rogue"])
        .with_ability(Ability::prowl("{U}"))
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
}
