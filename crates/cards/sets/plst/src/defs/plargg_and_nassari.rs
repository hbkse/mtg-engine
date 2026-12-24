use crate::ids::PLARGG_AND_NASSARI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, Predicate};

// Plargg and Nassari: At the beginning of your upkeep, each player exiles cards from the top of their library until they exile a nonland card. An opponent chooses a nonland card exiled this way. You may cast up to two spells from among the other cards exiled this way without paying their mana costs.
pub fn card() -> CardDefinition {
    // The nonland cards exiled from a library during this resolution.
    let exiled_this_way = || {
        ObjectFilter::card_in_exile()
            .not_type(CardType::Land)
            .with(Predicate::EventsThisTurn {
                event: Box::new(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Library)
                        .to(FilterZone::Exile),
                ),
                role: EventRole::Object,
                min: 1,
                max: None,
                window: Window::ThisResolution,
            })
    };
    CardDefinition::creature(
        PLARGG_AND_NASSARI,
        "Plargg and Nassari",
        "{3}{R}{R}",
        &["Orc", "Efreet"],
        5,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ExileFromTopUntil {
                    player: PlayerRef::ThatPlayer,
                    until: ExileUntil::Matching(
                        ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    ),
                    with_source: false,
                }),
            },
            // Rule 608.2d: an opponent makes the choice.
            Effect::choose_objects(PlayerRef::EachOpponent, exiled_this_way(), 1).named("chosen"),
            Effect::CastAnyNumber {
                what: Objects::Matching(exiled_this_way().other_than(Objects::named("chosen"))),
                free: true,
                play_lands: false,
                spells: None,
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
                max: Some(2),
            },
        ]))
        .with_text("At the beginning of your upkeep, each player exiles cards from the top of their library until they exile a nonland card. An opponent chooses a nonland card exiled this way. You may cast up to two spells from among the other cards exiled this way without paying their mana costs."),
    )
}
