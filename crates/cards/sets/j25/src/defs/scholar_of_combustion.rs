use crate::helpers::*;
use crate::ids::SCHOLAR_OF_COMBUSTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Scholar of Combustion: When this creature enters, exile up to one target instant or sorcery card from your graveyard. You may cast that card until the end of your next turn. (You still pay its costs. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCHOLAR_OF_COMBUSTION,
        "Scholar of Combustion",
        "{3}{R}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("When this creature enters, exile up to one target instant or sorcery card from your graveyard. You may cast that card until the end of your next turn."),
    )
}
