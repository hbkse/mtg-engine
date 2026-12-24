use crate::ids::MORDENKAINENS_POLYMORPH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Mordenkainen's Polymorph: Until end of turn, target creature becomes a Dragon with base power and toughness 4/4 and gains flying. (It loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        MORDENKAINENS_POLYMORPH,
        "Mordenkainen's Polymorph",
        "{1}{U}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_creature_types: true,
                add_subtypes: vec!["Dragon".into()],
                set_base_pt: Some((4, 4)),
                add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                ..Default::default()
            }),
        ),
    )
}
