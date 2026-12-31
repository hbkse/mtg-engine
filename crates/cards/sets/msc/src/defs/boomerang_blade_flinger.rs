use crate::helpers::*;
use crate::ids::BOOMERANG_BLADE_FLINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Boomerang, Blade Flinger: Whenever Boomerang attacks, he deals 1 damage to each opponent and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOOMERANG_BLADE_FLINGER,
        "Boomerang, Blade Flinger",
        "{1}{B}",
        &["Human", "Villain"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_attacks(ping_each_opponent_and_gain()).with_text(
            "Whenever Boomerang attacks, he deals 1 damage to each opponent and you gain 1 life.",
        ),
    )
}
