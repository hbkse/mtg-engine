use crate::helpers::*;
use crate::ids::BALDUVIAN_FROSTWAKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Balduvian Frostwaker: {U}, {T}: Target snow land becomes a 2/2 blue Elemental creature with flying. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALDUVIAN_FROSTWAKER,
        "Balduvian Frostwaker",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Snow),
            )],
            // Rule 611.2a: no duration, so it lasts indefinitely.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".into()],
                    set_colors: Some(vec![Color::Blue]),
                    set_base_pt: Some((2, 2)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("{U}, {T}: Target snow land becomes a 2/2 blue Elemental creature with flying. It's still a land."),
    )
}
