use crate::helpers::*;
use crate::ids::OBZEDAT_GHOST_COUNCIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Obzedat, Ghost Council: When Obzedat enters, target opponent loses 2 life and you gain 2 life.
// At the beginning of your end step, you may exile Obzedat. If you do, return it to the battlefield under its owner's control at the beginning of your next upkeep. It gains haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBZEDAT_GHOST_COUNCIL,
        "Obzedat, Ghost Council",
        "{1}{W}{W}{B}{B}",
        &["Spirit", "Advisor"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                lose(2, PlayerRef::Target(0)),
                Effect::gain_life(2),
            ]),
        )
        .with_text("When Obzedat enters, target opponent loses 2 life and you gain 2 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::Optional {
                    effect: Box::new(Effect::exile(Objects::Matching(ObjectFilter::attached_self()))),
                }.named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    // Rule 603.7c: "it" is the card just exiled.
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::Upkeep, Who::You))),
                        Effect::seq(vec![
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: true,
                                under: None,
                                attached_to: None,
                                tapped: false,
                                counters: vec![],
                            }.named("entered"),
                            gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                        ]),
                    ),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, you may exile Obzedat. If you do, return it to the battlefield under its owner's control at the beginning of your next upkeep. It gains haste."),
    )
}
