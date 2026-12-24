use crate::ids::GET_OUT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Get Out: Choose one —
// • Counter target creature or enchantment spell.
// • Return one or two target creatures and/or enchantments you own to your hand.
pub fn card() -> CardDefinition {
    let yours = || {
        ObjectFilter::permanent()
            .any_type(&[CardType::Creature, CardType::Enchantment])
            .you_own()
    };
    CardDefinition::instant(GET_OUT, "Get Out", "{U}{U}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Enchantment]),
            )],
            Effect::counter(0),
        ),
        (
            vec![
                TargetSpec::object(yours()),
                TargetSpec::object(yours()).optional(),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
    ])
}
