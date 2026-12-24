use crate::helpers::mana;
use crate::ids::CHAKRAM_SLINGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Chakram Slinger: Partner with Chakram Retriever (When this creature enters, target player may put Chakram Retriever into their hand from their library, then shuffle.)
// {R}, {T}: This creature deals 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAKRAM_SLINGER,
        "Chakram Slinger",
        "{4}{R}",
        &["Human", "Warrior"],
        2,
        4,
    )
    // Rule 702.124j.
    .partner_with("Chakram Retriever")
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(2, 0),
        )
        .with_text("{R}, {T}: This creature deals 2 damage to target player or planeswalker."),
    )
}
