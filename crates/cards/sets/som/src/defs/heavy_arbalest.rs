use crate::ids::HEAVY_ARBALEST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Heavy Arbalest: Equipped creature doesn't untap during its controller's untap step.
// Equipped creature has "{T}: This creature deals 2 damage to any target."
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEAVY_ARBALEST, "Heavy Arbalest", "{3}", "{4}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::any_target()],
                    Effect::damage(2, 0),
                )
                .with_text("{T}: This creature deals 2 damage to any target."),
            ),
        }))
}
