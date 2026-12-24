use crate::ids::GHOST_LIT_RAIDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::TargetSpec;

// Ghost-Lit Raider: {2}{R}, {T}: This creature deals 2 damage to target creature.
// Channel — {3}{R}, Discard this card: It deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOST_LIT_RAIDER,
        "Ghost-Lit Raider",
        "{2}{R}",
        &["Spirit"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}{R}").unwrap()), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("{2}{R}, {T}: This creature deals 2 damage to target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{3}{R}").unwrap()),
                Cost::DiscardThis,
            ],
            vec![TargetSpec::creature()],
            Effect::damage(4, 0),
        )
        .with_text("Channel — {3}{R}, Discard this card: It deals 4 damage to target creature."),
    )
}
