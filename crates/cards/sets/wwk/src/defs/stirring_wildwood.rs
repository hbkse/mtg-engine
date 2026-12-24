use crate::helpers::*;
use crate::ids::STIRRING_WILDWOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Stirring Wildwood: This land enters tapped.
// {T}: Add {G} or {W}.
// {1}{G}{W}: Until end of turn, this land becomes a 3/4 green and white Elemental creature with reach. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(STIRRING_WILDWOOD, "Stirring Wildwood")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Green, ManaType::White]))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}{W}")],
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".to_string()],
                            set_colors: Some(vec![Color::Green, Color::White]),
                            set_base_pt: Some((3, 4)),
                            add_abilities: vec![Ability::Keyword(Keyword::Reach)],
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("{1}{G}{W}: Until end of turn, this land becomes a 3/4 green and white Elemental creature with reach. It's still a land."),
        )
}
