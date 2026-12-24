use crate::helpers::*;
use crate::ids::SIGURD_JARL_OF_RAVENSTHORPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Sigurd, Jarl of Ravensthorpe: Vigilance, trample, lifelink
// Boast — {1}: Put a lore counter on target Saga you control or remove one from it. (Activate only if this creature attacked this turn and only once each turn.)
// Whenever you put a lore counter on a Saga you control, put a +1/+1 counter on up to one other target creature.
pub fn card() -> CardDefinition {
    let sagas = || ObjectFilter::permanent().subtype("Saga").you_control();
    let put = || put_counters(Objects::Target(0), CounterKind::lore(), 1);
    CardDefinition::creature(SIGURD_JARL_OF_RAVENSTHORPE, "Sigurd, Jarl of Ravensthorpe", "{R}{G}{W}", &["Human", "Warrior"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample, Keyword::Lifelink])
        .with_ability(
            Ability::boast(
                vec![mana("{1}")],
                vec![TargetSpec::object(sagas())],
                // Rule 608.2d: chosen as it resolves; a counter can't be
                // removed from a Saga with none.
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().with_counter(CounterKind::lore()),
                    },
                    Effect::ChoiceOf(vec![
                        put(),
                        Effect::RemoveCounters {
                            from: Objects::Target(0),
                            counter: CounterKind::lore(),
                            count: Amount::Fixed(1),
                        },
                    ]),
                    put(),
                ),
            )
            .with_text("Boast — {1}: Put a lore counter on target Saga you control or remove one from it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::a_counter_put(sagas(), CounterKind::lore(), Who::You),
                vec![TargetSpec::creature().other().optional()],
                plus_counter(Objects::Target(0)),
            )
            .with_text("Whenever you put a lore counter on a Saga you control, put a +1/+1 counter on up to one other target creature."),
        )
}
