use crate::helpers::*;
use crate::ids::TATYOVA_STEWARD_OF_TIDES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Tatyova, Steward of Tides: Land creatures you control have flying.
// Whenever a land you control enters, if you control seven or more lands, up to one target land you control becomes a 3/3 Elemental creature with haste. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TATYOVA_STEWARD_OF_TIDES,
        "Tatyova, Steward of Tides",
        "{G}{G}{U}",
        &["Merfolk", "Druid"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Land]))
            .you_control(),
        ability: Box::new(Ability::Keyword(Keyword::Flying)),
    }))
    .with_ability(
        Ability::triggered_if(
            landfall(),
            control_at_least(
                ObjectFilter::permanent().with_type(CardType::Land),
                7,
            ),
            vec![land_you_control().optional()],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".to_string()],
                    set_base_pt: Some((3, 3)),
                    add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("Whenever a land you control enters, if you control seven or more lands, up to one target land you control becomes a 3/3 Elemental creature with haste. It's still a land."),
    )
}
