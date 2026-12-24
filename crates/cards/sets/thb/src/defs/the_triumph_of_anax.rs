use crate::ids::THE_TRIUMPH_OF_ANAX;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Triumph of Anax: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Until end of turn, target creature gains trample and gets +X/+0, where X is the number of lore counters on this Saga.
// IV — Target creature you control fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_TRIUMPH_OF_ANAX, "The Triumph of Anax", "{2}{R}")
        .with_ability(
            Ability::chapter(
                &[1, 2, 3],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Trample),
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(CounterKind::lore()),
                        },
                        toughness: Amount::Fixed(0),
                    },
                ]),
            )
            .with_text("I, II, III — Until end of turn, target creature gains trample and gets +X/+0, where X is the number of lore counters on this Saga."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![
                    TargetSpec::object(ObjectFilter::creature().you_control()),
                    TargetSpec::object(ObjectFilter::creature().opponent_controls()).optional(),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            )
            .with_text("IV — Target creature you control fights up to one target creature you don't control."),
        )
}
