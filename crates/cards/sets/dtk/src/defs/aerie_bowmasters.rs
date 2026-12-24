use crate::ids::AERIE_BOWMASTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Aerie Bowmasters: Reach (This creature can block creatures with flying.)
// Megamorph {5}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERIE_BOWMASTERS,
        "Aerie Bowmasters",
        "{2}{G}{G}",
        &["Dog", "Archer"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::megamorph("{5}{G}"))
}
