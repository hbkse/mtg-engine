use crate::ids::STORM_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Storm Spirit: Flying
// {T}: This creature deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_SPIRIT,
        "Storm Spirit",
        "{3}{G}{W}{U}",
        &["Elemental", "Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("{T}: This creature deals 2 damage to target creature."),
    )
}
