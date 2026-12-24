use crate::ids::PRIMAL_PLASMA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Primal Plasma: As this creature enters, it becomes your choice of a 3/3 creature, a 2/2 creature with flying, or a 1/6 creature with defender.
pub fn card() -> CardDefinition {
    let becomes = |p: i32, t: i32, keyword: Option<Keyword>| CharacteristicChanges {
        set_base_pt: Some((p, t)),
        add_abilities: keyword.map(Ability::Keyword).into_iter().collect(),
        ..Default::default()
    };
    CardDefinition::creature(
        PRIMAL_PLASMA,
        "Primal Plasma",
        "{3}{U}",
        &["Elemental", "Shapeshifter"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::Static(StaticAbility::AsEntersBecomes {
        options: vec![
            becomes(3, 3, None),
            becomes(2, 2, Some(Keyword::Flying)),
            becomes(1, 6, Some(Keyword::Defender)),
        ],
        by_coin_flip: false,
    }))
}
