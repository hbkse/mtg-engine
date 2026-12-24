use crate::helpers::*;
use crate::ids::HARPOON_SNIPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harpoon Sniper: {W}, {T}: This creature deals X damage to target attacking or blocking creature, where X is the number of Merfolk you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARPOON_SNIPER,
        "Harpoon Sniper",
        "{2}{W}",
        &["Merfolk", "Archer"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Merfolk").you_control()),
            },
        )
        .with_text("{W}, {T}: This creature deals X damage to target attacking or blocking creature, where X is the number of Merfolk you control."),
    )
}
