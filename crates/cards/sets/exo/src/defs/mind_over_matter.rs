use crate::ids::MIND_OVER_MATTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mind Over Matter: Discard a card: You may tap or untap target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIND_OVER_MATTER, "Mind Over Matter", "{2}{U}{U}{U}{U}")
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardCard],
                vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Land,
                ]))],
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::Untap(Objects::Target(0)),
                    ])),
                },
            )
            .with_text("Discard a card: You may tap or untap target artifact, creature, or land."),
        )
}
