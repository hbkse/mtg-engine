use crate::ids::ENLISTED_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Enlisted Wurm: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENLISTED_WURM, "Enlisted Wurm", "{4}{G}{W}", &["Wurm"], 5, 5)
        .with_ability(Ability::cascade())
}
