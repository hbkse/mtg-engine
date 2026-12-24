use crate::ids::OJUTAI_INTERCEPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Ojutai Interceptor: Flying
// Megamorph {3}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OJUTAI_INTERCEPTOR,
        "Ojutai Interceptor",
        "{3}{U}",
        &["Bird", "Soldier"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::megamorph("{3}{U}"))
}
