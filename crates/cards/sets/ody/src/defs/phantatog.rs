use crate::ids::PHANTATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Phantatog: Sacrifice an enchantment: This creature gets +1/+1 until end of turn.
// Discard a card: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHANTATOG, "Phantatog", "{1}{W}{U}", &["Atog"], 1, 2)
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
        .with_ability(
            Ability::activated(vec![Cost::DiscardCard], vec![], Effect::pump_self(1, 1))
                .with_text("Discard a card: This creature gets +1/+1 until end of turn."),
        )
}
