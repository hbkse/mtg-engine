use crate::ids::CORRUPTED_SHAPESHIFTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Corrupted Shapeshifter: Devoid (This card has no color.)
// As this creature enters, it becomes your choice of a 3/3 creature with flying, a 2/5 creature with vigilance, or a 0/12 creature with defender.
pub fn card() -> CardDefinition {
    let becomes = |p: i32, t: i32, keyword: Keyword| CharacteristicChanges {
        set_base_pt: Some((p, t)),
        add_abilities: vec![Ability::Keyword(keyword)],
        ..Default::default()
    };
    CardDefinition::creature(
        CORRUPTED_SHAPESHIFTER,
        "Corrupted Shapeshifter",
        "{3}{U}",
        &["Eldrazi", "Shapeshifter"],
        0,
        0,
    )
    .star_pt(true, true)
    .devoid()
    .with_ability(Ability::Static(StaticAbility::AsEntersBecomes {
        options: vec![
            becomes(3, 3, Keyword::Flying),
            becomes(2, 5, Keyword::Vigilance),
            becomes(0, 12, Keyword::Defender),
        ],
        by_coin_flip: false,
    }))
}
