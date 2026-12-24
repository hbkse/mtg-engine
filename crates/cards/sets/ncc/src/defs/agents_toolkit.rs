use crate::helpers::*;
use crate::ids::AGENTS_TOOLKIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Agent's Toolkit: This artifact enters with a +1/+1 counter, a flying counter, a deathtouch counter, and a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// Whenever a creature you control enters, you may move a counter from this artifact onto that creature.
// {2}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    let enters_with = |counter: CounterKind| {
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter,
            count: Amount::Fixed(1),
            condition: None,
        })
    };
    CardDefinition::artifact(AGENTS_TOOLKIT, "Agent's Toolkit", "{1}{G}{U}")
        .with_subtypes(&["Clue"])
        .with_ability(enters_with(CounterKind::PlusOnePlusOne))
        .with_ability(enters_with(named("flying")))
        .with_ability(enters_with(named("deathtouch")))
        .with_ability(enters_with(CounterKind::shield()))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::when(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().with_any_counter(),
                    },
                    Effect::Optional {
                        // Rule 122.5: a counter of any kind it has (ruling).
                        effect: Box::new(Effect::MoveCounters {
                            from: Objects::This,
                            to: Objects::Triggering,
                            counter: None,
                            count: Some(Amount::Fixed(1)),
                        }),
                    },
                ),
            )
            .with_text("Whenever a creature you control enters, you may move a counter from this artifact onto that creature."),
        )
        .with_ability(clue_draw("artifact"))
}
