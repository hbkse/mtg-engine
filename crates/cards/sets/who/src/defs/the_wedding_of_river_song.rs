use crate::ids::THE_WEDDING_OF_RIVER_SONG;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Wedding of River Song: Draw two cards, then you may exile a nonland card from your hand with a number of time counters on it equal to its mana value. Then target opponent does the same. Cards exiled this way that don't have suspend gain suspend.
// Time travel. (For each suspended card you own and each permanent you control with a time counter on it, you may add or remove a time counter.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        THE_WEDDING_OF_RIVER_SONG,
        "The Wedding of River Song",
        "{2}{W}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            draw_two_then_suspend(PlayerRef::Controller, "exiled"),
            // Rule 608.2c: "does the same".
            Effect::performed_by(
                PlayerRef::Target(0),
                draw_two_then_suspend(PlayerRef::Target(0), "exiled by opponent"),
            ),
            Effect::time_travel(),
        ]),
    )
}

/// `player` draws two cards, then may exile a nonland card from their hand
/// with a number of time counters on it equal to its mana value; if it
/// doesn't have suspend, it gains suspend.
fn draw_two_then_suspend(player: PlayerRef, exiled: &'static str) -> Effect {
    let card = || Objects::named(exiled);
    Effect::seq(vec![
        Effect::DrawCards {
            player,
            count: Amount::Fixed(2),
        },
        Effect::ChooseCards {
            chooser: player,
            from: CardSource::HandOf(player),
            filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
            min: 0,
            max: 1,
            destination: CardDestination::Exile,
            rest: RestDestination::Stay,
            together: vec![],
        }
        .named(exiled),
        Effect::PutCounters {
            on: card(),
            counter: CounterKind::time(),
            count: Amount::Quantity {
                of: card(),
                what: Quantity::CardManaValue,
            },
        },
        Effect::gain_suspend(card()),
    ])
}
