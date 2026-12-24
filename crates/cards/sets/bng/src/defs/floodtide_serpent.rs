use crate::ids::FLOODTIDE_SERPENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Floodtide Serpent: This creature can't attack unless you return an enchantment you control to its owner's hand. (This cost is paid as attackers are declared.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOODTIDE_SERPENT,
        "Floodtide Serpent",
        "{4}{U}",
        &["Serpent"],
        4,
        4,
    )
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(ObjectFilter::attached_self(), Who::Any, ManaCost::default())
            .with_other_costs(vec![Cost::return_permanent(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            )]),
    ))
}
