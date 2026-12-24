use crate::ids::BUDDING_INSURGENT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Budding Insurgent: Vigilance
// Sacrifice this creature: Destroy target artifact or enchantment. If that permanent was a legendary enchantment, draw a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUDDING_INSURGENT,
        "Budding Insurgent",
        "{2}{G}",
        &["Dryad", "Scout"],
        3,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 608.2h: as it last existed if it was destroyed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Enchantment)
                            .supertype(Supertype::Legendary),
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Sacrifice this creature: Destroy target artifact or enchantment. If that permanent was a legendary enchantment, draw a card. Activate only as a sorcery."),
    )
}
