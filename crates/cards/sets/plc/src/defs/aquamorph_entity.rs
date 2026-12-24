use crate::ids::AQUAMORPH_ENTITY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Aquamorph Entity: As this creature enters or is turned face up, it becomes your choice of 5/1 or 1/5.
// Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    let pt = |p: i32, t: i32| CharacteristicChanges {
        set_base_pt: Some((p, t)),
        ..Default::default()
    };
    CardDefinition::creature(
        AQUAMORPH_ENTITY,
        "Aquamorph Entity",
        "{2}{U}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rules 614.1c / 708.11: a replacement effect, chosen as it enters and
    // again each time it's turned face up.
    .with_ability(Ability::Static(
        StaticAbility::AsEntersBecomes {
            options: vec![pt(5, 1), pt(1, 5)],
            by_coin_flip: false,
        }
        .or_as_turned_face_up(),
    ))
    .with_ability(Ability::morph("{2}{U}"))
}
