use crate::helpers::*;
use crate::ids::THELONITE_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Thelonite Druid: {1}{G}, {T}, Sacrifice a creature: Forests you control become 2/3 creatures until end of turn. They're still lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THELONITE_DRUID,
        "Thelonite Druid",
        "{2}{G}",
        &["Human", "Cleric", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{G}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::permanent().subtype("Forest").you_control()),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((2, 3)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{1}{G}, {T}, Sacrifice a creature: Forests you control become 2/3 creatures until end of turn. They're still lands."),
    )
}
