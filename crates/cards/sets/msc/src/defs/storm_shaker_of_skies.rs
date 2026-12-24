use crate::ids::STORM_SHAKER_OF_SKIES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Storm, Shaker of Skies: Flying
// When Storm enters, destroy up to one target artifact, enchantment, or creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STORM_SHAKER_OF_SKIES, "Storm, Shaker of Skies", "{4}{G}{G}", &["Mutant", "Hero"], 4, 3)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                        ObjectFilter::creature().with_keyword(Keyword::Flying),
                    ]))
                    .optional(),
                ],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When Storm enters, destroy up to one target artifact, enchantment, or creature with flying."),
        )
}
