use crate::helpers::*;
use crate::ids::DESPERATE_PLEA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Desperate Plea: As an additional cost to cast this spell, sacrifice a creature.
// Choose one or both —
// • Return target creature card from your graveyard to the battlefield if its power is less than or equal to the sacrificed creature's power.
// • Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESPERATE_PLEA, "Desperate Plea", "{1}{B}")
        .with_subtypes(&["Lesson"])
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    // The sacrificed creature's power as it last existed (608.2h) minus the
                    // card's is at least 0.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(Amount::Quantity {
                                    of: Objects::PermanentsPaidForCost,
                                    what: Quantity::Power,
                                }),
                                Box::new(Amount::Quantity {
                                    of: Objects::Target(0),
                                    what: Quantity::Power,
                                }),
                            ),
                            n: 0,
                        },
                        Effect::put_onto_battlefield(Objects::Target(0)),
                    ),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
