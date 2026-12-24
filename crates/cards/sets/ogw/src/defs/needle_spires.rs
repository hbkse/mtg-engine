use crate::helpers::*;
use crate::ids::NEEDLE_SPIRES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Needle Spires: This land enters tapped.
// {T}: Add {R} or {W}.
// {2}{R}{W}: Until end of turn, this land becomes a 2/1 red and white Elemental creature with double strike. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(NEEDLE_SPIRES, "Needle Spires")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Red, ManaType::White]))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}{W}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_colors: Some(vec![Color::Red, Color::White]),
                        set_base_pt: Some((2, 1)),
                        add_abilities: vec![Ability::Keyword(Keyword::DoubleStrike)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}{R}{W}: Until end of turn, this land becomes a 2/1 red and white Elemental creature with double strike. It's still a land."),
        )
}
