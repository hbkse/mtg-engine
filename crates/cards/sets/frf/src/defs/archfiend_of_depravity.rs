use crate::ids::ARCHFIEND_OF_DEPRAVITY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Archfiend of Depravity: Flying
// At the beginning of each opponent's end step, that player chooses up to two creatures they control, then sacrifices the rest.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHFIEND_OF_DEPRAVITY,
        "Archfiend of Depravity",
        "{3}{B}{B}",
        &["Demon"],
        5,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Opponent),
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature().controlled_by_that_player(),
                        count: Amount::Fixed(2),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }),
                }.named("chosen"),
                Effect::its_controller_sacrifices(Objects::Matching(
                    ObjectFilter::creature()
                        .opponent_controls()
                        .other_than(Objects::named("chosen")),
                )),
            ]),
        )
        .with_text("At the beginning of each opponent's end step, that player chooses up to two creatures they control, then sacrifices the rest."),
    )
}
