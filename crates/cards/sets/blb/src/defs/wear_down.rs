use crate::helpers::*;
use crate::ids::WEAR_DOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Wear Down: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// Destroy target artifact or enchantment. If the gift was promised, instead destroy two target artifacts and/or enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WEAR_DOWN, "Wear Down", "{1}{G}")
        .gift(Gift::Card)
        .spell(
            vec![
                TargetSpec::object(artifact_or_enchantment()).unless_gift_promised(),
                TargetSpec::object(artifact_or_enchantment())
                    .exactly(Amount::Fixed(2))
                    .if_gift_promised(),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
}
