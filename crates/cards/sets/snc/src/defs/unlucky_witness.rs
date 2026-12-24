use crate::ids::UNLUCKY_WITNESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Unlucky Witness: When this creature dies, exile the top two cards of your library. Until your next end step, you may play one of those cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNLUCKY_WITNESS,
        "Unlucky Witness",
        "{R}",
        &["Human", "Citizen"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(2)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::YourNextEndStep,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        up_to: Some(1),
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("When this creature dies, exile the top two cards of your library. Until your next end step, you may play one of those cards."),
    )
}
