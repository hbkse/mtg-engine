use crate::helpers::*;
use crate::ids::ARC_SPITTER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Arc Spitter: Equipped creature has "{1}: This creature deals 1 damage to target creature that's blocking it."
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ARC_SPITTER, "Arc Spitter", "{1}", "{1}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{1}")],
                    // Rule 509.1g: blocking it means in combat with it and
                    // not attacking (a creature it blocks is attacking).
                    vec![TargetSpec::object(
                        ObjectFilter::creature()
                            .in_combat_with_source()
                            .with(!Predicate::Attacking),
                    )],
                    Effect::damage(1, 0),
                )
                .with_text(
                    "{1}: This creature deals 1 damage to target creature that's blocking it.",
                ),
            ),
        }),
    )
}
