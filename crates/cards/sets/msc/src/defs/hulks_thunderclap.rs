use crate::helpers::*;
use crate::ids::HULKS_THUNDERCLAP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Hulk's Thunderclap: As an additional cost to cast this spell, you may behold a Gamma creature. (You may choose a Gamma creature you control or reveal a Gamma creature card from your hand.)
// Target creature you control deals damage equal to its power to another target creature. If this spell's additional cost was paid, destroy target noncreature artifact or noncreature enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HULKS_THUNDERCLAP, "Hulk's Thunderclap", "{1}{G}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any)
                .with_type(CardType::Creature)
                .subtype("Gamma"),
            count: 1,
            exile: false,
        }))
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
                // Rule 601.2c: chosen only if the additional cost is paid.
                TargetSpec::object(artifact_or_enchantment().not_type(CardType::Creature))
                    .if_bargained()
                    .separate_word(),
            ],
            Effect::seq(vec![
                deals_its(0, 1, Quantity::Power),
                Effect::when(
                    Condition::AdditionalCostPaid,
                    Effect::Destroy(Objects::Target(2)),
                ),
            ]),
        )
}
