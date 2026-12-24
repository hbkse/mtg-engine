use crate::ids::KAYA_BANE_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaya, Bane of the Dead: Your opponents and permanents your opponents control with hexproof can be the targets of spells and abilities you control as though they didn't have hexproof.
// −3: Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KAYA_BANE_OF_THE_DEAD,
        "Kaya, Bane of the Dead",
        "{3}{W/B}{W/B}{W/B}",
        "Kaya",
        7,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::TargetAsThoughNoHexproof {
        players: Who::Opponent,
        objects: ObjectFilter::permanent().opponent_controls(),
    }))
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("−3: Exile target creature."),
    )
}
