//! Ripple (rule 702.60): "Ripple N" means "When you cast this spell, you
//! may reveal the top N cards of your library, or, if there are fewer than
//! N cards in your library, you may reveal all the cards in your library.
//! If you reveal cards from your library this way, you may cast any of
//! those cards with the same name as this spell without paying their mana
//! costs, then put all revealed cards not cast this way on the bottom of
//! your library in any order" (702.60a). Each instance triggers separately
//! (702.60b).
//!
//! How it's built: a builder over existing primitives, a "when you cast this
//! spell" trigger that optionally reveals the top N cards, remembers them
//! (`Effect::call`), casts any number of the same-named ones from
//! among them for free (`Effect::CastAnyNumber`, 608.2g), then puts the
//! tracked cards still in the library on the bottom in any order (a card that
//! was cast is a new object, 400.7, and no longer tracked). The name is the
//! spell's as it is on the stack, or as it last existed there (608.2h).
//! Granted ripple ("spells you cast have ripple 4") is
//! `StaticAbility::SpellsYouCastHave` with this ability.

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use crate::target::ObjectFilter;

impl Ability {
    /// Ripple N (rule 702.60a).
    pub fn ripple(n: u32) -> Ability {
        let top = Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(n as i32)),
        };
        Self::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::call("revealed", top),
                    Effect::Reveal(Objects::named("revealed")),
                    Effect::cast_any_number(
                        Objects::Matching(
                            ObjectFilter::card_in_library()
                                .among(Objects::named("revealed"))
                                .same_name_as(Objects::Triggering),
                        ),
                        true,
                    ),
                    Effect::PutIntoLibrary {
                        what: Objects::named("revealed"),
                        position: LibraryPosition::BottomInAnyOrder,
                    },
                ])),
            },
        )
        .with_text(&format!("Ripple {n}"))
    }
}
