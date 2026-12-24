use crate::helpers::*;
use crate::ids::AGITATOR_ANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Agitator Ant: At the beginning of your end step, each player may put two +1/+1 counters on a creature they control. Goad each creature that had counters put on it this way. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AGITATOR_ANT, "Agitator Ant", "{2}{R}", &["Insect"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::seq(vec![
                // Rule 101.4: each player chooses, in turn order, before any
                // counter is put.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature().controlled_by_that_player(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                // Rule 122.6: each player puts their counters; a creature
                // that gets none isn't goaded.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::performed_by(
                            PlayerRef::ThatPlayer,
                            put_counters(
                                Objects::Matching(
                                    ObjectFilter::creature()
                                        .controlled_by_that_player()
                                        .among(Objects::named("chosen")),
                                ),
                                CounterKind::PlusOnePlusOne,
                                2,
                            ),
                        )
                        .named("countered"),
                        Effect::goad(Objects::named("countered")),
                    ])),
                },
            ]),
        )
        .with_text("At the beginning of your end step, each player may put two +1/+1 counters on a creature they control. Goad each creature that had counters put on it this way. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)"),
    )
}
