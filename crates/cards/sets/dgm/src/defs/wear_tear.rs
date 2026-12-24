use crate::ids::WEAR_TEAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wear // Tear
// Wear ({1}{R}, Instant): Destroy target artifact.
// Tear ({W}, Instant): Destroy target enchantment.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = WEAR_TEAR;
    let destroy = |t: CardType| {
        (
            vec![TargetSpec::object(ObjectFilter::permanent().with_type(t))],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    let (wear_targets, wear) = destroy(CardType::Artifact);
    let (tear_targets, tear) = destroy(CardType::Enchantment);
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Wear", "{1}{R}").spell(wear_targets, wear),
        CardDefinition::instant(id, "Tear", "{W}")
            .spell(tear_targets, tear)
            .with_keywords(&[Keyword::Fuse]),
    )
}
