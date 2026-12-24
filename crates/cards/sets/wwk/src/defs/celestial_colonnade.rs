use crate::helpers::*;
use crate::ids::CELESTIAL_COLONNADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Celestial Colonnade: This land enters tapped.
// {T}: Add {W} or {U}.
// {3}{W}{U}: Until end of turn, this land becomes a 4/4 white and blue Elemental creature with flying and vigilance. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(CELESTIAL_COLONNADE, "Celestial Colonnade")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::White, ManaType::Blue]))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}{U}")],
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".to_string()],
                            set_colors: Some(vec![Color::White, Color::Blue]),
                            set_base_pt: Some((4, 4)),
                            add_abilities: vec![
                                Ability::Keyword(Keyword::Flying),
                                Ability::Keyword(Keyword::Vigilance),
                            ],
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("{3}{W}{U}: Until end of turn, this land becomes a 4/4 white and blue Elemental creature with flying and vigilance. It's still a land."),
        )
}
