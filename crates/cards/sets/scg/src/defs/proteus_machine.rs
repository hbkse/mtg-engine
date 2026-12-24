use crate::helpers::*;
use crate::ids::PROTEUS_MACHINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;

// Proteus Machine: Morph {0} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, it becomes the creature type of your choice. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROTEUS_MACHINE,
        "Proteus Machine",
        "{3}",
        &["Shapeshifter"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::morph("{0}"))
    .with_ability(when_turned_face_up(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_chosen_type: true,
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ]),
        "When this creature is turned face up, it becomes the creature type of your choice.",
    ))
}
