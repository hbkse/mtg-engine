use crate::ids::IRINI_SENGIR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Irini Sengir: Green enchantment spells and white enchantment spells cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRINI_SENGIR,
        "Irini Sengir",
        "{2}{B}{B}",
        &["Vampire", "Dwarf"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell()
            .with_type(CardType::Enchantment)
            .color(Color::Green)
            .color(Color::White),
        amount: 2,
    }))
}
