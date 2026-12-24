use crate::helpers::*;
use crate::ids::ERTAI_THE_CORRUPTED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ertai, the Corrupted: {U}, {T}, Sacrifice a creature or enchantment: Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERTAI_THE_CORRUPTED,
        "Ertai, the Corrupted",
        "{2}{W}{U}{B}",
        &["Phyrexian", "Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{U}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Creature)
                        .with_type(CardType::Enchantment)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::spell()],
            Effect::counter(0),
        )
        .with_text("{U}, {T}, Sacrifice a creature or enchantment: Counter target spell."),
    )
}
