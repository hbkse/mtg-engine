use crate::ids::GUDUL_LURKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

use mtg_engine_core::target::*;

// Gudul Lurker: This creature can't be blocked.
// Megamorph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUDUL_LURKER, "Gudul Lurker", "{U}", &["Salamander"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(Ability::megamorph("{U}"))
}
