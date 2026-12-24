use crate::helpers::*;
use crate::ids::TREETOP_VILLAGE;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Treetop Village: This land enters tapped.
// {T}: Add {G}.
// {1}{G}: This land becomes a 3/3 green Ape creature with trample until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(TREETOP_VILLAGE, "Treetop Village")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Ape".into()],
                        set_colors: Some(vec![Color::Green]),
                        add_abilities: vec![Ability::Keyword(Trample)],
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{G}: This land becomes a 3/3 green Ape creature with trample until end of turn. It's still a land."),
        )
}
