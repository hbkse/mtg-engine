use crate::helpers::*;
use crate::ids::YEDORA_GRAVE_GARDENER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::subtypes::BasicLandType;

// Yedora, Grave Gardener: Whenever another nontoken creature you control dies, you may return it to the battlefield face down under its owner's control. It's a Forest land. (It has no other types or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YEDORA_GRAVE_GARDENER,
        "Yedora, Grave Gardener",
        "{4}{G}",
        &["Treefolk", "Druid"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other().token(false)),
            vec![],
            Effect::Optional {
                // Rules 708.2 / 708.3: it enters as that land.
                effect: Box::new(Effect::PutOntoBattlefieldFaceDown {
                    what: Objects::Triggering,
                    face_down: FaceDown::Land {
                        land_type: BasicLandType::Forest,
                    },
                    under: Some(PlayerRef::OwnerOf(That::Triggering)),
                    tapped: false,
                }),
            },
        )
        .with_text("Whenever another nontoken creature you control dies, you may return it to the battlefield face down under its owner's control. It's a Forest land. (It has no other types or abilities.)"),
    )
}
