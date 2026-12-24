use crate::helpers::*;
use crate::ids::DISMANTLING_WAVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dismantling Wave: For each opponent, destroy up to one target artifact or enchantment that player controls.
// Cycling {6}{W}{W} ({6}{W}{W}, Discard this card: Draw a card.)
// When you cycle this card, destroy all artifacts and enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISMANTLING_WAVE, "Dismantling Wave", "{2}{W}")
        .spell(
            vec![
                TargetSpec::object(artifact_or_enchantment().opponent_controls())
                    .one_per_controller(),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
        .with_ability(Ability::cycling("{6}{W}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![],
                Effect::Destroy(Objects::Matching(artifact_or_enchantment())),
            )
            .with_text("When you cycle this card, destroy all artifacts and enchantments."),
        )
}
