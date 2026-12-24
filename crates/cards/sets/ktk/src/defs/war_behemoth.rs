use crate::ids::WAR_BEHEMOTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// War Behemoth: Morph {4}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAR_BEHEMOTH, "War Behemoth", "{5}{W}", &["Beast"], 3, 6)
        .with_ability(Ability::morph("{4}{W}"))
}
