use crate::ids::ENCOUNTER_THE_UNKNOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Encounter the Unknown: Choose one —
// • Come in Peace — Exile the top two cards of your library. Until the end of your next turn, you may play those cards.
// • Shoot to Kill — Encounter the Unknown deals 2 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENCOUNTER_THE_UNKNOWN, "Encounter the Unknown", "{1}{R}{R}").modal(
        vec![
            (
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(2)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            ),
            (
                vec![],
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Each(ObjectFilter::creature()), Amount::Fixed(2)),
                        (DamageTo::Players(PlayerRef::EachPlayer), Amount::Fixed(2)),
                    ],
                ),
            ),
        ],
    )
}
