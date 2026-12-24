use crate::helpers::*;
use crate::ids::WITCH_HUNTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Witch Hunter: {T}: This creature deals 1 damage to target player or planeswalker.
// {1}{W}{W}, {T}: Return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITCH_HUNTER,
        "Witch Hunter",
        "{2}{W}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target player or planeswalker."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{W}"), Cost::Tap],
            vec![TargetSpec::object(opponents_creature())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "{1}{W}{W}, {T}: Return target creature an opponent controls to its owner's hand.",
        ),
    )
}
