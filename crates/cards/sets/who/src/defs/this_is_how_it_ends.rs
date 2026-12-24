use crate::ids::THIS_IS_HOW_IT_ENDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// This Is How It Ends: Target creature's owner shuffles it into their library, then faces a villainous choice — They lose 5 life, or they shuffle another creature they own into their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THIS_IS_HOW_IT_ENDS, "This Is How It Ends", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Shuffled,
            },
            Effect::faces_villainous_choice(
                PlayerRef::OwnerOfTarget(0),
                [
                    (
                        "They lose 5 life",
                        Effect::LoseLife {
                            player: PlayerRef::ThatPlayer,
                            amount: Amount::Fixed(5),
                        },
                    ),
                    (
                        "They shuffle another creature they own into their library",
                        Effect::seq(vec![
                            // Whoever controls it.
                            Effect::choose_objects(
                                PlayerRef::ThatPlayer,
                                ObjectFilter::creature().owned_by(ControllerFilter::ThatPlayer),
                                1,
                            )
                            .named("chosen"),
                            Effect::PutIntoLibrary {
                                what: Objects::named("chosen"),
                                position: LibraryPosition::Shuffled,
                            },
                        ]),
                    ),
                ],
            ),
        ]),
    )
}
