use crate::ids::SECOND_SIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Second Sight: Choose one —
// • Look at the top five cards of target opponent's library, then put them back in any order.
// • Look at the top five cards of your library, then put them back in any order.
// Entwine {U} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    let reorder = |of| Effect::PutIntoLibrary {
        what: Objects::TopOfLibrary {
            of,
            count: Box::new(Amount::Fixed(5)),
        },
        position: LibraryPosition::TopInAnyOrder,
    };
    CardDefinition::instant(SECOND_SIGHT, "Second Sight", "{2}{U}")
        .with_ability(Ability::entwine("{U}"))
        .modal(vec![
            (vec![TargetSpec::opponent()], reorder(PlayerRef::Target(0))),
            (vec![], reorder(PlayerRef::Controller)),
        ])
}
