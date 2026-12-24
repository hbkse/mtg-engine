use crate::helpers::*;
use crate::ids::SKELETAL_GRIMACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skeletal Grimace: Enchant creature
// Enchanted creature gets +1/+1 and has "{B}: Regenerate this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SKELETAL_GRIMACE,
        "Skeletal Grimace",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        ),
    }))
}
