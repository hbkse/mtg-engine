use crate::ids::ACIDIC_SLIME;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Acidic Slime: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// When this creature enters, destroy target artifact, enchantment, or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ACIDIC_SLIME, "Acidic Slime", "{3}{G}{G}", &["Ooze"], 2, 2)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                    Artifact,
                    Enchantment,
                    Land,
                ]))],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, destroy target artifact, enchantment, or land."),
        )
}
