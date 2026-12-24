use crate::ids::BACKSLIDE;
use mtg_engine_core::ability::{Ability, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Backslide: Turn target creature with a morph ability face down.
// Cycling {U} ({U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BACKSLIDE, "Backslide", "{1}{U}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword_ability(KeywordAbility::Morph, true),
            )],
            Effect::TurnFaceDown(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{U}"))
}
