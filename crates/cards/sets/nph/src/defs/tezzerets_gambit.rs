use crate::ids::TEZZERETS_GAMBIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tezzeret's Gambit: ({U/P} can be paid with either {U} or 2 life.)
// Draw two cards, then proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEZZERETS_GAMBIT, "Tezzeret's Gambit", "{3}{U/P}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(2), Effect::Proliferate]),
    )
}
