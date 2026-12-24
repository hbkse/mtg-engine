use crate::helpers::*;
use crate::ids::THE_AETHERSPARK;
use mtg_engine_core::ability::{Ability, DamageRecipient, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Aetherspark: As long as The Aetherspark is attached to a creature, The Aetherspark can't be attacked and has "Whenever equipped creature deals combat damage during your turn, put that many loyalty counters on The Aetherspark."
// +1: Attach The Aetherspark to up to one target creature you control. Put a +1/+1 counter on that creature.
// −5: Draw two cards.
// −10: Add ten mana of any one color.
pub fn card() -> CardDefinition {
    // Rule 301.5: it is attached to a creature.
    let attached_to_creature = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::attached_self().attached_to(ObjectFilter::creature()),
    };
    CardDefinition::planeswalker(
        THE_AETHERSPARK,
        "The Aetherspark",
        "{4}",
        "Equipment",
        4,
    )
    .legendary()
    .also_type(Artifact)
    .with_ability(Ability::as_long_as(
        attached_to_creature(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::MaxAttackersEachCombat(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        attached_to_creature(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::While {
                        trigger: Box::new(Trigger::deals_damage(
                            ObjectFilter::attached(),
                            Some(true),
                            DamageRecipient::Anything,
                        )),
                        condition: Condition::YourTurn,
                    },
                    vec![],
                    put_counters_amount(),
                )
                .with_text("Whenever equipped creature deals combat damage during your turn, put that many loyalty counters on The Aetherspark."),
            ),
        },
    ))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(creatures_you_control()).optional()],
            Effect::seq(vec![
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
                plus_one_counter_on(Objects::Target(0)),
            ]),
        )
        .with_text("+1: Attach The Aetherspark to up to one target creature you control. Put a +1/+1 counter on that creature."),
    )
    .with_ability(
        Ability::loyalty(-5, vec![], Effect::draw(2)).with_text("−5: Draw two cards."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 10,
            }),
        )
        .with_text("−10: Add ten mana of any one color."),
    )
}

fn put_counters_amount() -> Effect {
    Effect::PutCounters {
        on: Objects::This,
        counter: CounterKind::Loyalty,
        count: Amount::EventAmount,
    }
}
