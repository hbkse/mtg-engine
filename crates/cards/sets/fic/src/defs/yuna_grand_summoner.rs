use crate::helpers::*;
use crate::ids::YUNA_GRAND_SUMMONER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Yuna, Grand Summoner: Grand Summon — {T}: Add one mana of any color. When you next cast a creature spell this turn, that creature enters with two additional +1/+1 counters on it.
// Whenever another permanent you control is put into a graveyard from the battlefield, if it had one or more counters on it, you may put that number of +1/+1 counters on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YUNA_GRAND_SUMMONER, "Yuna, Grand Summoner", "{1}{G}{W}{U}", &["Human", "Cleric"], 1, 5)
        .legendary()
        // Rule 605.1a: a mana ability, delayed trigger (603.7a) and all.
        .with_ability(tap_mana_ability(Effect::seq(vec![
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
            Effect::Delayed {
                at: DelayedAt::YouNextCast(ObjectFilter::spell().with_type(CardType::Creature)),
                effect: Box::new(Effect::gain_ability(
                    Objects::Triggering,
                    Ability::Static(StaticAbility::EntersWithCounters {
                        filter: ObjectFilter::attached_self(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(2),
                        condition: None,
                    }),
                )),
                targets: vec![],
                this_turn: true,
            },
        ]))
        .with_text("Grand Summon — {T}: Add one mana of any color. When you next cast a creature spell this turn, that creature enters with two additional +1/+1 counters on it."))
        .with_ability(
            // "If it had one or more counters on it" is judged as it last
            // existed on the battlefield (rule 603.10a), which can't change,
            // so the trigger's own filter says it.
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent()
                        .you_control()
                        .other()
                        .with_any_counter(),
                    FilterZone::Battlefield,
                ),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        // Counters of every kind (its ruling).
                        count: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::TotalCounters,
                        },
                    }),
                },
            )
            .with_text("Whenever another permanent you control is put into a graveyard from the battlefield, if it had one or more counters on it, you may put that number of +1/+1 counters on target creature."),
        )
}
