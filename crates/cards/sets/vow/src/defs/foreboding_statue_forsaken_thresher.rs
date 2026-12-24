use crate::helpers::*;
use crate::ids::FOREBODING_STATUE_FORSAKEN_THRESHER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::turn::Step;

// Foreboding Statue: {T}: Add one mana of any color. Put an omen counter on this creature.
// At the beginning of your end step, if there are three or more omen counters on this creature, untap it, then transform it.
// // Forsaken Thresher: At the beginning of your first main phase, add one mana of any color.
pub fn card() -> CardDefinition {
    let any = || {
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        })
    };
    CardDefinition::artifact(
        FOREBODING_STATUE_FORSAKEN_THRESHER,
        "Foreboding Statue",
        "{3}",
    )
    .also_type(CardType::Creature)
    .with_subtypes(&["Construct"])
    .with_pt(1, 2)
    .with_ability(tap_mana_ability(Effect::seq(vec![
        any(),
        put_counters(Objects::This, named("omen"), 1),
    ])))
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("omen")),
                },
                n: 3,
            },
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::This),
                Effect::Transform(Objects::This),
            ]),
        )
        .with_text("At the beginning of your end step, if there are three or more omen counters on this creature, untap it, then transform it."),
    )
    .with_back_face(
        CardDefinition::artifact(
            FOREBODING_STATUE_FORSAKEN_THRESHER,
            "Forsaken Thresher",
            "",
        )
        .also_type(CardType::Creature)
        .with_subtypes(&["Construct"])
        .with_pt(5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                any(),
            )
            .with_text("At the beginning of your first main phase, add one mana of any color."),
        ),
    )
}
