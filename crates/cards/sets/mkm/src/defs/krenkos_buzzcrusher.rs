use crate::ids::KRENKOS_BUZZCRUSHER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Krenko's Buzzcrusher: Flying, trample
// When this creature enters, for each player, destroy up to one nonbasic land that player controls. For each land destroyed this way, its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRENKOS_BUZZCRUSHER,
        "Krenko's Buzzcrusher",
        "{2}{R}{R}",
        &["Insect", "Thopter"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Rules 608.2e, 101.4: the choices are made for each player in
            // turn, then the lands are destroyed together.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic)
                        .controlled_by_that_player(),
                    count: 1.into(),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::Destroy(Objects::named("chosen")),
            // Rule 701.8a: destroyed, wherever it went. Its controller, as it
            // last existed.
            Effect::each_player_may_find(
                PlayerRef::EachPlayer,
                Some(Condition::Happened {
                    event: EventFilter::new(EventKind::Destroyed)
                        .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land))
                        // The player who controlled it as it left.
                        .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                    window: Window::ThisResolution,
                }),
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            ),
        ]))
        .with_text("When this creature enters, for each player, destroy up to one nonbasic land that player controls. For each land destroyed this way, its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
