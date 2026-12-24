use crate::helpers::*;
use crate::ids::ARENSONS_AURA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arenson's Aura: {W}, Sacrifice an enchantment: Destroy target enchantment.
// {3}{U}{U}: Counter target enchantment spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARENSONS_AURA, "Arenson's Aura", "{2}{W}")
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
