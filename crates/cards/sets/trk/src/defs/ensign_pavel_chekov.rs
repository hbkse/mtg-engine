use crate::ids::ENSIGN_PAVEL_CHEKOV;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::ObjectFilter;

// Ensign Pavel Chekov: Strange new worlds — When Ensign Chekov enters, each opponent exiles the top X cards of their library, where X is the number of differently named lands you control. For each opponent, choose a land card that player owns exiled this way. You may play the chosen cards for as long as they remain exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENSIGN_PAVEL_CHEKOV,
        "Ensign Pavel Chekov",
        "{3}{U}",
        &["Human", "Pilot"],
        1,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::ThatPlayer,
                        count: Box::new(Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::permanent().with_type(CardType::Land).you_control(),
                            ),
                            what: Aggregate::DistinctNames,
                        }),
                    }).named("exiled"),
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Land)
                            .among(Objects::named("exiled")),
                        1,
                    ).named("chosen"),
                    Effect::MayPlay {
                        what: Objects::named("chosen"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ])),
            },
        )
        .with_text("Strange new worlds — When Ensign Chekov enters, each opponent exiles the top X cards of their library, where X is the number of differently named lands you control. For each opponent, choose a land card that player owns exiled this way. You may play the chosen cards for as long as they remain exiled."),
    )
}
