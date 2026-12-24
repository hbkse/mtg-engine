use crate::helpers::*;
use crate::ids::ENERGY_CHAMBER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Energy Chamber: At the beginning of your upkeep, choose one —
// • Put a +1/+1 counter on target artifact creature.
// • Put a charge counter on target noncreature artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENERGY_CHAMBER, "Energy Chamber", "{2}").with_ability(
        Ability::triggered_modal(
            Trigger::your_upkeep(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
                    )],
                    plus_one_counter_on(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(artifact().not_type(CardType::Creature))],
                    put_counters(Objects::Target(0), named("charge"), 1),
                ),
            ],
            false,
        )
        .with_text("At the beginning of your upkeep, choose one —"),
    )
}
