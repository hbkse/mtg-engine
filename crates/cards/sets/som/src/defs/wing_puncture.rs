use crate::ids::WING_PUNCTURE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wing Puncture: Target creature you control deals damage equal to its power to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WING_PUNCTURE, "Wing Puncture", "{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().you_control()),
            TargetSpec::object(ObjectFilter::creature().with_keyword(Keyword::Flying))
                .separate_word(),
        ],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Target(1),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
