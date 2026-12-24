use crate::helpers::nonland_permanent;
use crate::ids::UNEXPLAINED_ABSENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Unexplained Absence: For each player, exile up to one target nonland permanent that player controls. For each permanent exiled this way, its controller cloaks the top card of their library. (To cloak a card, put it onto the battlefield face down as a 2/2 creature with ward {2}. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNEXPLAINED_ABSENCE, "Unexplained Absence", "{3}{W}").spell(
        // One word for each player (rule 115.3), so each target must still
        // be that player's as this resolves (608.2b).
        vec![
            TargetSpec::object(nonland_permanent().opponent_controls()).optional(),
            TargetSpec::object(nonland_permanent().you_control()).optional(),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::PutOntoBattlefieldFaceDown {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::ThatPlayer,
                        // The permanents that player controlled as they left.
                        count: Box::new(Amount::CountEvents {
                            event: EventFilter::new(EventKind::ZoneChange)
                                .from(FilterZone::Battlefield)
                                .to(FilterZone::Exile)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        }),
                    },
                    face_down: FaceDown::Cloak,
                    under: Some(PlayerRef::ThatPlayer),
                    tapped: false,
                }),
            },
        ]),
    )
}
