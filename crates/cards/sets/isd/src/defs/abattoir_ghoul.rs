use crate::ids::ABATTOIR_GHOUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation};

// Abattoir Ghoul: First strike
// Whenever a creature dealt damage by this creature this turn dies, you gain life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABATTOIR_GHOUL, "Abattoir Ghoul", "{3}{B}", &["Zombie"], 3, 2)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature().with(Predicate::Source(SourceRelation::DamagedByIt)),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("Whenever a creature dealt damage by this creature this turn dies, you gain life equal to that creature's toughness."))
}
