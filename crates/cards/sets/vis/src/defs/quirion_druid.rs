use crate::helpers::*;
use crate::ids::QUIRION_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quirion Druid: {G}, {T}: Target land becomes a 2/2 green creature that's still a land. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUIRION_DRUID,
        "Quirion Druid",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_colors: Some(vec![Color::Green]),
                    set_base_pt: Some((2, 2)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("{G}, {T}: Target land becomes a 2/2 green creature that's still a land."),
    )
}
