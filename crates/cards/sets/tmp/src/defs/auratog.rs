use crate::ids::AURATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Auratog: Sacrifice an enchantment: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AURATOG, "Auratog", "{1}{W}", &["Atog"], 1, 2).with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            )],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Sacrifice an enchantment: This creature gets +2/+2 until end of turn."),
    )
}
