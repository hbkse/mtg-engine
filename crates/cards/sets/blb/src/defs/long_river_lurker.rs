use crate::helpers::*;
use crate::ids::LONG_RIVER_LURKER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Long River Lurker: Ward {1}
// Other Frogs you control have ward {1}.
// When this creature enters, target creature you control can't be blocked this turn. Whenever that creature deals combat damage this turn, you may exile it. If you do, return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    // "That creature" is fixed as the delayed trigger is created (603.7c).
    let that_creature = ObjectFilter::creature().with(Predicate::IsTarget(0));
    CardDefinition::creature(
        LONG_RIVER_LURKER,
        "Long River Lurker",
        "{2}{U}",
        &["Frog", "Scout"],
        2,
        3,
    )
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .subtype("Frog")
            .you_control()
            .other(),
        ability: Box::new(Ability::ward("{1}", 0)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                Effect::delayed(
                    // Once per combat damage step, however many recipients
                    // it damages at once (510.2, 603.2c).
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::On(
                        EventFilter::new(EventKind::SourceDealtDamage)
                            .source(that_creature)
                            .with(EventPredicate::Combat(true)),
                    ))),
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::exile(Objects::Target(0)).named("exiled"),
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: true,
                                under: None,
                                attached_to: None,
                                tapped: false,
                                counters: vec![],
                            },
                        ])),
                    },
                ),
            ]),
        )
        .with_text("When this creature enters, target creature you control can't be blocked this turn. Whenever that creature deals combat damage this turn, you may exile it. If you do, return it to the battlefield under its owner's control."),
    )
}
