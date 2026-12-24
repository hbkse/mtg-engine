use crate::helpers::*;
use crate::ids::FALLEN_FERROMANCER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fallen Ferromancer: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// {1}{R}, {T}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALLEN_FERROMANCER,
        "Fallen Ferromancer",
        "{3}{R}",
        &["Phyrexian", "Human", "Shaman"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}{R}, {T}: This creature deals 1 damage to any target."),
    )
}
