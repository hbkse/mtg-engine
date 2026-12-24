use crate::helpers::*;
use crate::ids::SHAMBLING_VENT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Shambling Vent: This land enters tapped.
// {T}: Add {W} or {B}.
// {1}{W}{B}: Until end of turn, this land becomes a 2/3 white and black Elemental creature with lifelink. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHAMBLING_VENT, "Shambling Vent")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::White, ManaType::Black]))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}{B}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_colors: Some(vec![Color::White, Color::Black]),
                        set_base_pt: Some((2, 3)),
                        add_abilities: vec![Ability::Keyword(Keyword::Lifelink)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{W}{B}: Until end of turn, this land becomes a 2/3 white and black Elemental creature with lifelink. It's still a land."),
        )
}
