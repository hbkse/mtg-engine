use crate::helpers::*;
use crate::ids::WELDER_AUTOMATON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Welder Automaton: {3}{R}: This creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WELDER_AUTOMATON,
        "Welder Automaton",
        "{2}",
        &["Construct"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(vec![mana("{3}{R}")], vec![], each_opponent_damage(1))
            .with_text("{3}{R}: This creature deals 1 damage to each opponent."),
    )
}
