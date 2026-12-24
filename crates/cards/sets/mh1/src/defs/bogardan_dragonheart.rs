use crate::helpers::*;
use crate::ids::BOGARDAN_DRAGONHEART;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Bogardan Dragonheart: Sacrifice another creature: Until end of turn, this creature becomes a Dragon with base power and toughness 4/4, flying, and haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGARDAN_DRAGONHEART,
        "Bogardan Dragonheart",
        "{2}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature().other())],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    // Rule 205.1a: replaces its creature types.
                    lose_all_creature_types: true,
                    add_subtypes: vec!["Dragon".into()],
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![
                        Ability::Keyword(Keyword::Flying),
                        Ability::Keyword(Keyword::Haste),
                    ],
                    ..Default::default()
                }),
            ),
        )
        .with_text("Sacrifice another creature: Until end of turn, this creature becomes a Dragon with base power and toughness 4/4, flying, and haste."),
    )
}
