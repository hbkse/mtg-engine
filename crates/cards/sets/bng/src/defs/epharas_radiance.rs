use crate::helpers::*;
use crate::ids::EPHARAS_RADIANCE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ephara's Radiance: Enchant creature
// Enchanted creature has "{1}{W}, {T}: You gain 3 life."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EPHARAS_RADIANCE,
        "Ephara's Radiance",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::Tap],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("{1}{W}, {T}: You gain 3 life."),
        ),
    }))
}
