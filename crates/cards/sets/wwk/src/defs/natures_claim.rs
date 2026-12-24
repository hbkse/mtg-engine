use crate::ids::NATURES_CLAIM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nature's Claim: Destroy target artifact or enchantment. Its controller gains 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURES_CLAIM, "Nature's Claim", "{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
        )],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Fixed(4),
            },
            Effect::Destroy(Objects::Target(0)),
        ]),
    )
}
