use crate::helpers::*;
use crate::ids::SPRINGJAW_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Springjaw Trap: Flash
// {4}, {T}, Sacrifice this artifact: It deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPRINGJAW_TRAP, "Springjaw Trap", "{1}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("{4}, {T}, Sacrifice this artifact: It deals 3 damage to any target."),
        )
}
