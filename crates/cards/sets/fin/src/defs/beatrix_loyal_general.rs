use crate::ids::BEATRIX_LOYAL_GENERAL;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Beatrix, Loyal General: Vigilance (Attacking doesn't cause this creature to tap.)
// At the beginning of combat on your turn, you may attach any number of Equipment you control to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEATRIX_LOYAL_GENERAL,
        "Beatrix, Loyal General",
        "{4}{W}{W}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().subtype("Equipment").you_control(),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::Attach {
                    what: Objects::named("chosen"),
                    to: Objects::Target(0),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, you may attach any number of Equipment you control to target creature you control."),
    )
}
