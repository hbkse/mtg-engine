use crate::helpers::*;
use crate::ids::TEFERIS_CARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Enchantment;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teferi's Care: {W}, Sacrifice an enchantment: Destroy target enchantment.
// {3}{U}{U}: Counter target enchantment spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEFERIS_CARE, "Teferi's Care", "{2}{W}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{W}"),
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(Enchantment)
                            .you_control(),
                    ),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{W}, Sacrifice an enchantment: Destroy target enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}{U}")],
                vec![TargetSpec::object(
                    ObjectFilter::spell().with_type(Enchantment),
                )],
                Effect::counter(0),
            )
            .with_text("{3}{U}{U}: Counter target enchantment spell."),
        )
}
