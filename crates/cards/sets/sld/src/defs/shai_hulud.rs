use crate::helpers::*;
use crate::ids::SHAI_HULUD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Shai-Hulud: Trample, indestructible
// When this creature enters, destroy all artifacts and enchantments. For each player who controlled a permanent destroyed this way, search your library for a basic land card or a Desert card. Put those cards onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    // Rule 701.8a: only those actually destroyed (not regenerated or
    // indestructible), each player's as they controlled them.
    let players = || Amount::CountPlayers {
        players: PlayerRef::EachPlayer,
        condition: Box::new(Condition::Happened {
            event: EventFilter::new(EventKind::Destroyed)
                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
            window: Window::ThisResolution,
        }),
    };
    CardDefinition::creature(SHAI_HULUD, "Shai-Hulud", "{6}{G}{G}{G}", &["Wurm"], 12, 12)
        .with_keywords(&[Keyword::Trample, Keyword::Indestructible])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Destroy(Objects::Matching(artifact_or_enchantment())),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: players(),
                        n: 1,
                    },
                    Effect::Search {
                        filter: ObjectFilter::card_in_library().any_of(vec![
                            ObjectFilter::basic_land_card_in_library(),
                            ObjectFilter::card_in_library().subtype("Desert"),
                        ]),
                        max: players(),
                        together: vec![],
                        destination: CardDestination::BattlefieldTapped,
                        shuffle: true,
                    },
                    // Nothing to search for; the shuffle is its own
                    // instruction.
                    Effect::Shuffle {
                        player: PlayerRef::Controller,
                    },
                ),
            ]))
            .with_text("When this creature enters, destroy all artifacts and enchantments. For each player who controlled a permanent destroyed this way, search your library for a basic land card or a Desert card. Put those cards onto the battlefield tapped, then shuffle."),
        )
}
