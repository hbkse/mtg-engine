use crate::ids::TAHNGARTHS_GLARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tahngarth's Glare: Look at the top three cards of target opponent's library, then put them back in any order. That player looks at the top three cards of your library, then puts them back in any order.
pub fn card() -> CardDefinition {
    let top = |of: PlayerRef| Objects::TopOfLibrary {
        of,
        count: Box::new(Amount::Fixed(3)),
    };
    // Rule 701.20e: looking is its own instruction (with one card there is
    // nothing to order).
    let look_and_order = |of: PlayerRef, looker: PlayerRef| {
        Effect::seq(vec![
            Effect::LookAt {
                what: top(of),
                player: looker,
            },
            Effect::PutIntoLibrary {
                what: top(of),
                position: LibraryPosition::TopInAnyOrder,
            },
        ])
    };
    CardDefinition::sorcery(TAHNGARTHS_GLARE, "Tahngarth's Glare", "{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            look_and_order(PlayerRef::Target(0), PlayerRef::Controller),
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(look_and_order(PlayerRef::Controller, PlayerRef::Target(0))),
            },
        ]),
    )
}
