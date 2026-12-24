use crate::helpers::*;
use crate::ids::DECONSTRUCTION_HAMMER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deconstruction Hammer: Equipped creature gets +1/+1 and has "{3}, {T}, Sacrifice Deconstruction Hammer: Destroy target artifact or enchantment."
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DECONSTRUCTION_HAMMER, "Deconstruction Hammer", "{W}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::permanent().granting_source()),
                ],
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Destroy(Objects::Target(0)),
            )),
        }))
}
