use crate::helpers::*;
use crate::ids::WORF_DEFIANT_COMMANDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};

// Worf, Defiant Commander: When Worf enters, create a 2/1 red Klingon Warrior creature token with haste.
// Battlefront — Whenever you attack, exile the top X cards of your library, where X is the number of opponents you attacked this turn. Until the end of your next turn, you may play those cards.
pub fn card() -> CardDefinition {
    // Rule 508.1b: an opponent a creature was declared attacking, not only
    // their planeswalkers or battles.
    let opponents_attacked = Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::happened_this_turn(
            EventFilter::attacked(Who::You)
                .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
        )),
    };
    CardDefinition::creature(
        WORF_DEFIANT_COMMANDER,
        "Worf, Defiant Commander",
        "{2}{R}{W}{B}",
        &["Klingon", "Warrior", "Officer"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("trc", token_ids::KLINGON_WARRIOR),
            1,
        ))
        .with_text("When Worf enters, create a 2/1 red Klingon Warrior creature token with haste."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(opponents_attacked),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("Battlefront — Whenever you attack, exile the top X cards of your library, where X is the number of opponents you attacked this turn. Until the end of your next turn, you may play those cards."),
    )
}
