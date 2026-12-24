use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

/// "Volo's Journal, a legendary colorless Book artifact token with hexproof
/// and 'Whenever you cast a creature spell, note one of its creature types
/// that hasn't been noted for Volo's Journal.'"
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Volo's Journal", &["Book"])
        .legendary()
        .with_keywords(&[Keyword::Hexproof])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
                vec![],
                Effect::NoteCreatureTypeOf(Objects::Triggering),
            )
            .with_text("Whenever you cast a creature spell, note one of its creature types that hasn't been noted for this artifact."),
        )
}
