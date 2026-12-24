use crate::helpers::*;
use crate::ids::SHIELDHIDE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Shieldhide Dragon: Flying, lifelink
// Megamorph {5}{W}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, put a +1/+1 counter on each other Dragon creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIELDHIDE_DRAGON,
        "Shieldhide Dragon",
        "{5}{W}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(Ability::megamorph("{5}{W}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            put_counters(
                Objects::Matching(creatures_you_control().subtype("Dragon").other()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("When this creature is turned face up, put a +1/+1 counter on each other Dragon creature you control."),
    )
}
