use crate::helpers::*;
use crate::ids::KNIGHT_OF_THE_EBON_LEGION;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Knight of the Ebon Legion: {2}{B}: This creature gets +3/+3 and gains deathtouch until end of turn.
// At the beginning of your end step, if a player lost 4 or more life this turn, put a +1/+1 counter on this creature. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_EBON_LEGION,
        "Knight of the Ebon Legion",
        "{B}",
        &["Vampire", "Knight"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(3, 3),
                Effect::gain_keyword(Objects::This, Deathtouch),
            ]),
        )
        .with_text("{2}{B}: This creature gets +3/+3 and gains deathtouch until end of turn."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if", checked as it triggers and
        // resolves.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::ForAnyPlayer {
                players: PlayerRef::EachPlayer,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::SumEvents {
                        event: EventFilter::new(EventKind::LifeLost)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisTurn,
                    },
                    n: 4,
                }),
            },
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("At the beginning of your end step, if a player lost 4 or more life this turn, put a +1/+1 counter on this creature."),
    )
}
