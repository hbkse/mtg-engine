use crate::helpers::*;
use crate::ids::STORMWING_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Stormwing Dragon: Flying, first strike
// Megamorph {5}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, put a +1/+1 counter on each other Dragon creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STORMWING_DRAGON, "Stormwing Dragon", "{5}{R}", &["Dragon"], 3, 3)
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(Ability::megamorph("{5}{R}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(creatures_you_control().subtype("Dragon").other()),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature is turned face up, put a +1/+1 counter on each other Dragon creature you control."),
    )
}
