use crate::ids::AIRSHIP_CRASH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Airship Crash: Destroy target artifact, enchantment, or creature with flying.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(AIRSHIP_CRASH, "Airship Crash", "{2}{G}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with_type(CardType::Artifact),
                ObjectFilter::permanent().with_type(CardType::Enchantment),
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ]))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{2}"))
}
