use crate::ids::NERVOUS_GARDENER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nervous Gardener: Disguise {G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, search your library for a land card with a basic land type, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let mut filter = ObjectFilter::card_in_library().with_type(CardType::Land);
    for t in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        filter = filter.subtype(t);
    }
    CardDefinition::creature(NERVOUS_GARDENER, "Nervous Gardener", "{1}{G}", &["Dryad"], 2, 2)
        .with_ability(Ability::disguise("{G}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![],
                Effect::search_library(filter, 1, CardDestination::Hand),
            )
            .with_text("When this creature is turned face up, search your library for a land card with a basic land type, reveal it, put it into your hand, then shuffle."),
        )
}
