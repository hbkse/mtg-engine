use crate::ids::REALITY_SHIFT;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::*;

// Reality Shift: Exile target creature. Its controller manifests the top card of their library. (That player puts the top card of their library onto the battlefield face down as a 2/2 creature. If it's a creature card, it can be turned face up any time for its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REALITY_SHIFT, "Reality Shift", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::PutOntoBattlefieldFaceDown {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::ControllerOfTarget(0),
                    count: Box::new(Amount::Fixed(1)),
                },
                face_down: FaceDown::Manifest,
                under: Some(PlayerRef::ControllerOfTarget(0)),
                tapped: false,
            },
        ]),
    )
}
