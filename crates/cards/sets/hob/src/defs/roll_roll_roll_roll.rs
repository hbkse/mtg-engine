use crate::helpers::*;
use crate::ids::ROLL_ROLL_ROLL_ROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roll-Roll-Roll-Roll: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III, IV — Exile up to one target creature or land you control. If you do, return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ROLL_ROLL_ROLL_ROLL, "Roll-Roll-Roll-Roll", "{2}{U}").with_ability(
        Ability::chapter(
            &[1, 2, 3, 4],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[Creature, Land]).you_control(),
            )
            .optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    // "It": the target, as the card it became in exile (603.7c).
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }),
                ),
            ]),
        )
        .with_text("I, II, III, IV — Exile up to one target creature or land you control. If you do, return it to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
