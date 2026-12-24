use crate::helpers::*;
use crate::ids::MOLTING_SNAKESKIN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Molting Snakeskin: Enchant creature
// Enchanted creature gets +2/+0 and has "{2}{B}: Regenerate this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MOLTING_SNAKESKIN,
        "Molting Snakeskin",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{2}{B}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{2}{B}: Regenerate this creature."),
        ),
    }))
}
