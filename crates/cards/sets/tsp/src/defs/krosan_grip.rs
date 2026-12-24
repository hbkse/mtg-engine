use crate::ids::KROSAN_GRIP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Krosan Grip: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KROSAN_GRIP, "Krosan Grip", "{2}{G}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
