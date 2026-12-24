use crate::helpers::*;
use crate::ids::GILRAEN_DUNEDAIN_PROTECTOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Gilraen, Dúnedain Protector: {2}, {T}: Exile another target creature you control. You may return that card to the battlefield under its owner's control. If you don't, at the beginning of the next end step, return that card to the battlefield under its owner's control with a vigilance counter and a lifelink counter on it.
pub fn card() -> CardDefinition {
    let back = |counters: Vec<(CounterKind, Amount)>| Effect::PutOntoBattlefield {
        what: Objects::named("exiled"),
        owner_controls: true,
        under: None,
        attached_to: None,
        tapped: false,
        counters,
    };
    CardDefinition::creature(GILRAEN_DUNEDAIN_PROTECTOR, "Gilraen, Dúnedain Protector", "{2}{W}", &["Human", "Noble"], 2, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::Optional {
                        effect: Box::new(back(vec![]).named("returned")),
                    },
                    // "If you don't": it didn't return.
                    Effect::when(
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: Amount::named("returned"),
                            n: 1,
                        })),
                        at_next_end_step(back(vec![
                            (named("vigilance"), Amount::Fixed(1)),
                            (named("lifelink"), Amount::Fixed(1)),
                        ])),
                    ),
                ]),
            )
            .with_text("{2}, {T}: Exile another target creature you control. You may return that card to the battlefield under its owner's control. If you don't, at the beginning of the next end step, return that card to the battlefield under its owner's control with a vigilance counter and a lifelink counter on it."),
        )
}
