use crate::helpers::*;
use crate::ids::ALPHARAEL_DREAMING_ACOLYTE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Alpharael, Dreaming Acolyte: When Alpharael enters, draw two cards. Then discard two cards unless you discard an artifact card.
// During your turn, Alpharael has deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALPHARAEL_DREAMING_ACOLYTE,
        "Alpharael, Dreaming Acolyte",
        "{1}{U}{B}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                // Rule 701.9a: an artifact card put from hand into the
                // graveyard this way is discarded.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("taken"),
                        n: 0,
                    },
                    discard(2),
                ),
            ]),
        )
        .with_text("When Alpharael enters, draw two cards. Then discard two cards unless you discard an artifact card."),
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
        },
    ))
}
