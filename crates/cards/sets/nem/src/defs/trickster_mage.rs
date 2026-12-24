use crate::helpers::*;
use crate::ids::TRICKSTER_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trickster Mage: {U}, {T}, Discard a card: You may tap or untap target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRICKSTER_MAGE,
        "Trickster Mage",
        "{U}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap, Cost::DiscardCard],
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
        .with_text(
            "{U}, {T}, Discard a card: You may tap or untap target artifact, creature, or land.",
        ),
    )
}
