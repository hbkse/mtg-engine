use crate::helpers::*;
use crate::ids::WATCHFUL_AUTOMATON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Watchful Automaton: {2}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WATCHFUL_AUTOMATON, "Watchful Automaton", "{3}", &["Construct"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(vec![mana("{2}{U}")], vec![], Effect::scry(1))
                .with_text("{2}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
        )
}
