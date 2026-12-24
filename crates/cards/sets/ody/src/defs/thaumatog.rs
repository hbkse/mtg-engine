use crate::ids::THAUMATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thaumatog: Sacrifice a land: This creature gets +1/+1 until end of turn.
// Sacrifice an enchantment: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THAUMATOG, "Thaumatog", "{1}{G}{W}", &["Atog"], 1, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Sacrifice a land: This creature gets +1/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Sacrifice an enchantment: This creature gets +1/+1 until end of turn."),
        )
}
