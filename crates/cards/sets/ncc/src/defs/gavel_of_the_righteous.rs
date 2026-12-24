use crate::helpers::*;
use crate::ids::GAVEL_OF_THE_RIGHTEOUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Gavel of the Righteous: At the beginning of combat on your turn, put a charge counter on this Equipment.
// Equipped creature gets +1/+1 for each counter on this Equipment.
// As long as this Equipment has four or more counters on it, equipped creature has double strike.
// Equip—Pay {3} or remove a counter from this Equipment.
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::TotalCounters,
    };
    CardDefinition::artifact(GAVEL_OF_THE_RIGHTEOUS, "Gavel of the Righteous", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text(
                "At the beginning of combat on your turn, put a charge counter on this Equipment.",
            ),
        )
        // Rule 122.1: counters of every kind.
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: counters(),
            toughness: counters(),
        }))
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: counters(),
                n: 4,
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
            },
        ))
        // Rules 702.6a / 118.8: one or the other.
        .with_ability(Ability::equip_with(
            vec![Cost::OneOf(vec![
                mana("{3}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 1),
            ])],
            "Pay {3} or remove a counter from this Equipment",
            false,
        ))
}
