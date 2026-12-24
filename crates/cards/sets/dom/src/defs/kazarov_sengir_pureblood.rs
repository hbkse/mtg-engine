use crate::helpers::*;
use crate::ids::KAZAROV_SENGIR_PUREBLOOD;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kazarov, Sengir Pureblood: Flying
// Whenever a creature an opponent controls is dealt damage, put a +1/+1 counter on Kazarov.
// {3}{R}: Kazarov deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAZAROV_SENGIR_PUREBLOOD,
        "Kazarov, Sengir Pureblood",
        "{5}{B}{B}",
        &["Vampire"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(opponents_creatures()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever a creature an opponent controls is dealt damage, put a +1/+1 counter on Kazarov."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("{3}{R}: Kazarov deals 2 damage to target creature."),
    )
}
