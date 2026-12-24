use crate::helpers::*;
use crate::ids::SAVAGE_SILHOUETTE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Savage Silhouette: Enchant creature
// Enchanted creature gets +2/+2 and has "{1}{G}: Regenerate this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SAVAGE_SILHOUETTE,
        "Savage Silhouette",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{1}{G}: Regenerate this creature."),
        ),
    }))
}
