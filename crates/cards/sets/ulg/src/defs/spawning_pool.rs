use crate::helpers::*;
use crate::ids::SPAWNING_POOL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Spawning Pool: This land enters tapped.
// {T}: Add {B}.
// {1}{B}: This land becomes a 1/1 black Skeleton creature with "{B}: Regenerate this creature" until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    let regenerate =
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature");
    CardDefinition::land(SPAWNING_POOL, "Spawning Pool")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Skeleton".into()],
                        set_colors: Some(vec![Color::Black]),
                        add_abilities: vec![regenerate],
                        set_base_pt: Some((1, 1)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{B}: This land becomes a 1/1 black Skeleton creature with \"{B}: Regenerate this creature\" until end of turn. It's still a land."),
        )
}
