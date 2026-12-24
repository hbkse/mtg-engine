use crate::ids::SIGARDAS_VANGUARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// Sigarda's Vanguard: Flash
// Flying
// Whenever this creature enters or attacks, choose any number of creatures with different powers. Those creatures gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGARDAS_VANGUARD,
        "Sigarda's Vanguard",
        "{4}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![Together::DifferentPowers],
                }
                .named("chosen"),
                Effect::gain_keyword(Objects::named("chosen"), Keyword::DoubleStrike),
            ]),
        )
        .with_text("Whenever this creature enters or attacks, choose any number of creatures with different powers. Those creatures gain double strike until end of turn."),
    )
}
