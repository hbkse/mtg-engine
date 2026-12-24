use crate::helpers::*;
use crate::ids::ENTROPIC_BATTLECRUISER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Deathtouch, Flying},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Entropic Battlecruiser: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 1+ | Whenever an opponent discards a card, they lose 3 life.
// 8+ | Flying, deathtouch
// Whenever this Spacecraft attacks, each opponent discards a card. Each opponent who can't loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENTROPIC_BATTLECRUISER, "Entropic Battlecruiser", "{3}{B}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(3, 10)
        .with_ability(Ability::station())
        .station_symbol(
            1,
            vec![Ability::triggered(
                Trigger::discards(Who::Opponent),
                vec![],
                lose(3, PlayerRef::Triggering),
            )
            .with_text("Whenever an opponent discards a card, they lose 3 life.")],
            false,
        )
        .station_symbol(
            8,
            vec![
                Ability::Keyword(Flying),
                Ability::Keyword(Deathtouch),
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        // Rule 701.9a: a player with no cards in hand can't
                        // discard.
                        effect: Box::new(Effect::if_else(
                            Condition::AmountAtLeast {
                                amount: count(ObjectFilter::card_in_hand().controlled_by_that_player()),
                                n: 1,
                            },
                            Effect::Discard {
                                player: PlayerRef::ThatPlayer,
                                count: Some(Amount::Fixed(1)),
                            },
                            lose(3, PlayerRef::ThatPlayer),
                        )),
                    },
                )
                .with_text("Whenever this Spacecraft attacks, each opponent discards a card. Each opponent who can't loses 3 life."),
            ],
            true,
        )
}
