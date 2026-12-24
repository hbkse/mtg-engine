use crate::ids::PRIMAL_CLAY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::CharacteristicChanges;

// Primal Clay: As this creature enters, it becomes your choice of a 3/3 artifact creature, a 2/2 artifact creature with flying, or a 1/6 Wall artifact creature with defender in addition to its other types. (A creature with defender can't attack.)
pub fn card() -> CardDefinition {
    // It is already an artifact creature; the Wall option adds the
    // subtype (rule 205.1b: "in addition to its other types").
    let becomes = |p: i32, t: i32, keyword: Option<Keyword>, wall: bool| CharacteristicChanges {
        set_base_pt: Some((p, t)),
        add_abilities: keyword.map(Ability::Keyword).into_iter().collect(),
        add_subtypes: if wall { vec!["Wall".into()] } else { vec![] },
        ..Default::default()
    };
    CardDefinition::creature(PRIMAL_CLAY, "Primal Clay", "{4}", &["Shapeshifter"], 0, 0)
        .also_type(Artifact)
        .star_pt(true, true)
        .with_ability(Ability::Static(StaticAbility::AsEntersBecomes {
            options: vec![
                becomes(3, 3, None, false),
                becomes(2, 2, Some(Keyword::Flying), false),
                becomes(1, 6, Some(Keyword::Defender), true),
            ],
            by_coin_flip: false,
        }))
}
