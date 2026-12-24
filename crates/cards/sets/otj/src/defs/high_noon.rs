use crate::helpers::*;
use crate::ids::HIGH_NOON;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// High Noon: Each player can't cast more than one spell each turn.
// {4}{R}, Sacrifice this enchantment: It deals 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIGH_NOON, "High Noon", "{1}{W}")
        .with_ability(Ability::Static(StaticAbility::CantCast {
            // Rules 601.2i / 101.2: a second spell would be the second or
            // later its caster cast this turn.
            spells: ObjectFilter::spell().nth_or_later_spell_this_turn(2),
            casters: Who::Any,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{R}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(5, 0),
            )
            .with_text("{4}{R}, Sacrifice this enchantment: It deals 5 damage to any target."),
        )
}
