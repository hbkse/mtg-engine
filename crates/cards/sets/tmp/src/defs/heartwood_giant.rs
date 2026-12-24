use crate::ids::HEARTWOOD_GIANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heartwood Giant: {T}, Sacrifice a Forest: This creature deals 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTWOOD_GIANT,
        "Heartwood Giant",
        "{3}{G}{G}",
        &["Giant"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Forest").you_control()),
            ],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(2, 0),
        )
        .with_text("{T}, Sacrifice a Forest: This creature deals 2 damage to target player or planeswalker."),
    )
}
