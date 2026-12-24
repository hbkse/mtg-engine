use crate::ids::PARAPET;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Parapet: You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step. Creatures you control get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PARAPET, "Parapet", "{1}{W}")
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::attached_self(),
        }))
        // Rule 603.7g: casting it when a sorcery couldn't have been
        // creates a delayed trigger, controlled by its caster.
        .with_ability(Ability::Static(
            StaticAbility::DelayedIfCastWithoutSorceryTiming {
                at: mtg_engine_core::state::DelayedAt::NextCleanup,
                effect: Box::new(Effect::its_controller_sacrifices(Objects::Triggering)),
            },
        ))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control(),
            0,
            1,
        ))
}
