use crate::helpers::*;
use crate::ids::MIDNIGHT_COVENANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Midnight Covenant: Enchant creature
// Enchanted creature has "{B}: This creature gets +1/+1 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MIDNIGHT_COVENANT,
        "Midnight Covenant",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
                .with_text("{B}: This creature gets +1/+1 until end of turn."),
        ),
    }))
}
