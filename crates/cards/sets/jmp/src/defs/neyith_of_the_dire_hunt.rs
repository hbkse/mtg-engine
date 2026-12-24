use crate::helpers::*;
use crate::ids::NEYITH_OF_THE_DIRE_HUNT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Neyith of the Dire Hunt: Whenever one or more creatures you control fight or become blocked, draw a card.
// At the beginning of combat on your turn, you may pay {2}{R/G}. If you do, double target creature's power until end of turn. That creature must be blocked this combat if able. ({R/G} can be paid with either {R} or {G}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEYITH_OF_THE_DIRE_HUNT,
        "Neyith of the Dire Hunt",
        "{2}{G}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for a fight or a declaration of blockers.
            Trigger::AnyOf(vec![
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Fought).object(creatures_you_control()),
                ),
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Blocks)
                        .with(EventPredicate::BecameBlocked(creatures_you_control())),
                ),
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more creatures you control fight or become blocked, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{R/G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::double_power(Objects::Target(0)),
                    Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::must_be_blocked_if_able(),
                    ))),
                ]))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {2}{R/G}. If you do, double target creature's power until end of turn. That creature must be blocked this combat if able."),
    )
}
