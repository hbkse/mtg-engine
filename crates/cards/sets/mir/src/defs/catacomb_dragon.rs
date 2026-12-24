use crate::ids::CATACOMB_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Catacomb Dragon: Flying
// Whenever this creature becomes blocked by a nonartifact, non-Dragon creature, that creature gets -X/-0 until end of turn, where X is half the creature's power, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATACOMB_DRAGON,
        "Catacomb Dragon",
        "{4}{B}{B}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: Some(
                    ObjectFilter::creature()
                        .not_type(CardType::Artifact)
                        .not_subtype("Dragon"),
                ),
            },
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: Amount::Scaled(
                    Box::new(Amount::Half {
                        of: Box::new(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Power,
                        }),
                        round_up: false,
                    }),
                    -1,
                ),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature becomes blocked by a nonartifact, non-Dragon creature, that creature gets -X/-0 until end of turn, where X is half the creature's power, rounded down."),
    )
}
