use crate::helpers::*;
use crate::ids::FORBIDDING_WATCHTOWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Forbidding Watchtower: This land enters tapped.
// {T}: Add {W}.
// {1}{W}: This land becomes a 1/5 white Soldier creature until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(FORBIDDING_WATCHTOWER, "Forbidding Watchtower")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Soldier".into()],
                        set_colors: Some(vec![Color::White]),
                        set_base_pt: Some((1, 5)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{W}: This land becomes a 1/5 white Soldier creature until end of turn. It's still a land."),
        )
}
