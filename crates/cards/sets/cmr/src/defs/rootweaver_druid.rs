use crate::ids::ROOTWEAVER_DRUID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rootweaver Druid: When this creature enters, each opponent may search their library for up to three basic land cards. They each put one of those cards onto the battlefield tapped under your control and the rest onto the battlefield tapped under their control. Then each player who searched their library this way shuffles.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("found"));
    let put = |what: Objects, under: PlayerRef| Effect::PutOntoBattlefield {
        what,
        owner_controls: false,
        tapped: true,
        counters: vec![],
        under: Some(under),
        attached_to: None,
    };
    CardDefinition::creature(
        ROOTWEAVER_DRUID,
        "Rootweaver Druid",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            // A search they decline doesn't shuffle.
            effect: Box::new(Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Search {
                        filter: ObjectFilter::basic_land_card_in_library(),
                        max: Amount::Fixed(3),
                        together: vec![],
                        destination: CardDestination::Stay,
                        shuffle: false,
                    }
                    .named("found"),
                    Effect::choose_objects(PlayerRef::ThatPlayer, found(), 1).named("given"),
                    // One instruction: they enter at the same time.
                    Effect::AsOthersEnter {
                        enter: Box::new(put(Objects::named("given"), PlayerRef::Controller)),
                        with: Box::new(put(
                            Objects::Matching(found().other_than(Objects::named("given"))),
                            PlayerRef::ThatPlayer,
                        )),
                    },
                    Effect::Shuffle {
                        player: PlayerRef::ThatPlayer,
                    },
                ])),
            }),
        })
        .with_text("When this creature enters, each opponent may search their library for up to three basic land cards. They each put one of those cards onto the battlefield tapped under your control and the rest onto the battlefield tapped under their control. Then each player who searched their library this way shuffles."),
    )
}
