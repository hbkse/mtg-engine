use crate::ids::COMET_STORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Comet Storm: Multikicker {1} (You may pay an additional {1} any number of times as you cast this spell.)
// Choose any target, then choose another target for each time this spell was kicked. Comet Storm deals X damage to each of them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMET_STORM, "Comet Storm", "{X}{R}{R}")
        .with_ability(Ability::multikicker("{1}"))
        .spell(
            vec![
                TargetSpec::any_target(),
                // Rules 601.2c / 702.33d: one more target for each time it
                // was kicked, known as the targets are chosen.
                TargetSpec::any_target()
                    .exactly(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TimesKicked,
                    })
                    .different_from_target(0),
            ],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::X,
            },
        )
}
