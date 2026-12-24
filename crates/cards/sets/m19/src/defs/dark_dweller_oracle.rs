use crate::helpers::*;
use crate::ids::DARK_DWELLER_ORACLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::target::ObjectFilter;

// Dark-Dweller Oracle: {1}, Sacrifice a creature: Exile the top card of your library. You may play that card this turn. (You still pay its costs. You can play a land this way only if you have an available land play remaining.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARK_DWELLER_ORACLE,
        "Dark-Dweller Oracle",
        "{1}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("{1}, Sacrifice a creature: Exile the top card of your library. You may play that card this turn."),
    )
}
