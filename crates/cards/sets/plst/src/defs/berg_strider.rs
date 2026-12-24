use crate::ids::BERG_STRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Berg Strider: When this creature enters, tap target artifact or creature an opponent controls. If {S} was spent to cast this spell, that permanent doesn't untap during its controller's next untap step. ({S} is mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BERG_STRIDER, "Berg Strider", "{4}{U}", &["Giant", "Wizard"], 4, 4)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Creature])
                        .opponent_controls(),
                )],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    // Rules 107.4h / 400.7d: the snow mana spent on the
                    // spell this permanent was.
                    Effect::If {
                        condition: Condition::AmountAtLeast {
                            amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::SnowManaSpentToCast,
        },
                            n: 1,
                        },
                        then: Box::new(Effect::doesnt_untap_during_next_untap_step(
                            Objects::Target(0),
                            None,
                        )),
                        otherwise: None,
                    },
                ]),
            )
            .with_text("When this creature enters, tap target artifact or creature an opponent controls. If {S} was spent to cast this spell, that permanent doesn't untap during its controller's next untap step."),
        )
}
