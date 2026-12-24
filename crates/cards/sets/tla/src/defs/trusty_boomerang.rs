use crate::helpers::*;
use crate::ids::TRUSTY_BOOMERANG;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trusty Boomerang: Equipped creature has "{1}, {T}: Tap target creature. Return Trusty Boomerang to its owner's hand."
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TRUSTY_BOOMERANG, "Trusty Boomerang", "{1}", "{1}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{1}"), Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        Effect::Tap(Objects::Target(0)),
                        // Rule 201.5a: "Trusty Boomerang" is the object
                        // that granted the ability.
                        Effect::ReturnToHand(Objects::Matching(
                            ObjectFilter::permanent().granting_source(),
                        )),
                    ]),
                )
                .with_text(
                    "{1}, {T}: Tap target creature. Return Trusty Boomerang to its owner's hand.",
                ),
            ),
        }),
    )
}
