use crate::ids::HELIODS_INTERVENTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heliod's Intervention: Choose one —
// • Destroy X target artifacts and/or enchantments.
// • Target player gains twice X life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HELIODS_INTERVENTION, "Heliod's Intervention", "{X}{W}{W}").modal(vec![
        (
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Enchantment]),
                )
                .exactly(Amount::X),
            ],
            Effect::Destroy(Objects::EachTarget),
        ),
        (
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Scaled(Box::new(Amount::X), 2),
            },
        ),
    ])
}
