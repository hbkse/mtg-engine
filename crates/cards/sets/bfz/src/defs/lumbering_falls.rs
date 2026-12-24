use crate::helpers::*;
use crate::ids::LUMBERING_FALLS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Lumbering Falls: This land enters tapped.
// {T}: Add {G} or {U}.
// {2}{G}{U}: Until end of turn, this land becomes a 3/3 green and blue Elemental creature with hexproof. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(LUMBERING_FALLS, "Lumbering Falls")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Green, ManaType::Blue]))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}{U}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_colors: Some(vec![Color::Green, Color::Blue]),
                        set_base_pt: Some((3, 3)),
                        add_abilities: vec![Ability::Keyword(Keyword::Hexproof)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}{G}{U}: Until end of turn, this land becomes a 3/3 green and blue Elemental creature with hexproof. It's still a land."),
        )
}
