use crate::ids::FORTUNE_LOYAL_STEED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Fortune, Loyal Steed: When Fortune enters, scry 2.
// Whenever Fortune attacks while saddled, at end of combat, exile it and up to one creature that saddled it this turn, then return those cards to the battlefield under their owner's control.
// Saddle 1
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORTUNE_LOYAL_STEED,
        "Fortune, Loyal Steed",
        "{2}{W}",
        &["Beast", "Mount"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
            .with_text("When Fortune enters, scry 2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature().saddled_source(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    // Rule 400.7: Fortune and the chosen creature are exiled
                    // together and return together.
                    Effect::exile(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::attached_self(),
                        ObjectFilter::permanent().among(Objects::named("chosen")),
                    ]))).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            ),
        )
        .with_text("Whenever Fortune attacks while saddled, at end of combat, exile it and up to one creature that saddled it this turn, then return those cards to the battlefield under their owner's control."),
    )
    .with_ability(Ability::saddle(1))
}
