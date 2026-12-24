use crate::helpers::*;
use crate::ids::AZULA_RUTHLESS_FIREBENDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};

// Azula, Ruthless Firebender: Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
// Whenever Azula attacks, you may discard a card. Then you get an experience counter for each player who discarded a card this turn.
// {2}{B}: Until end of turn, Azula gets +1/+1 for each experience counter you have and gains menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZULA_RUTHLESS_FIREBENDER,
        "Azula, Ruthless Firebender",
        "{2}{B}",
        &["Human", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::firebending(1))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Optional {
                    effect: Box::new(discard(1)),
                },
                Effect::experience(
                    PlayerRef::Controller,
                    Amount::CountPlayers {
                        players: PlayerRef::EachPlayer,
                        condition: Box::new(Condition::happened_this_turn(
                            EventFilter::discarded(Who::Any)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        )),
                    },
                ),
            ]),
        )
        .with_text("Whenever Azula attacks, you may discard a card. Then you get an experience counter for each player who discarded a card this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::experience(PlayerRef::Controller),
                    toughness: Amount::experience(PlayerRef::Controller),
                },
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            ]),
        )
        .with_text("{2}{B}: Until end of turn, Azula gets +1/+1 for each experience counter you have and gains menace."),
    )
}
