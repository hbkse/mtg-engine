use crate::helpers::*;
use crate::ids::WHEN_WE_WERE_YOUNG;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// When We Were Young: Up to two target creatures each get +2/+2 until end of turn. If you control an artifact and an enchantment, those creatures also gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHEN_WE_WERE_YOUNG, "When We Were Young", "{3}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
            Effect::when(
                Condition::All(vec![
                    you_control_one(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                    you_control_one(
                        ObjectFilter::permanent()
                            .with_type(CardType::Enchantment)
                            .you_control(),
                    ),
                ]),
                Effect::gain_keyword(Objects::EachTarget, Keyword::Lifelink),
            ),
        ]),
    )
}
