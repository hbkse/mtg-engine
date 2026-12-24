use crate::helpers::*;
use crate::ids::DEADLY_ROLLICK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deadly Rollick: If you control a commander, you may cast this spell without paying its mana cost.
// Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEADLY_ROLLICK, "Deadly Rollick", "{3}{B}")
        // Rules 118.9 / 903.3: an alternative cost of nothing; anyone's
        // commander will do (the ruling).
        .with_ability(free_if_you_control_a_commander())
        .spell(
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
}
