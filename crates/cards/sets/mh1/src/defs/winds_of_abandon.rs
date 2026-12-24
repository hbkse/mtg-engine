use crate::helpers::*;
use crate::ids::WINDS_OF_ABANDON;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Winds of Abandon: Exile target creature you don't control. For each creature exiled this way, its controller searches their library for a basic land card. Those players put those cards onto the battlefield tapped, then shuffle.
// Overload {4}{W}{W} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    // One search for as many lands as that player's creatures exiled this way;
    // none exiled, no search and no shuffle.
    let exile_and_fetch = |what: Objects, players: PlayerRef| {
        Effect::seq(vec![
            Effect::exile(what).named("exiled"),
            Effect::ForEachPlayer {
                players,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::basic_land_card_in_library(),
                        max: Amount::named("exiled"),
                        together: vec![],
                        destination: CardDestination::BattlefieldTapped,
                    },
                )),
            },
        ])
    };
    CardDefinition::sorcery(WINDS_OF_ABANDON, "Winds of Abandon", "{1}{W}")
        .spell(
            vec![TargetSpec::object(opponents_creature())],
            exile_and_fetch(Objects::Target(0), PlayerRef::ControllerOfTarget(0)),
        )
        .with_overload(
            "{4}{W}{W}",
            exile_and_fetch(
                Objects::Matching(opponents_creature()),
                PlayerRef::EachOpponent,
            ),
        )
}
