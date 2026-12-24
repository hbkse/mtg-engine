use crate::helpers::*;
use crate::ids::LAVACLAW_REACHES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Lavaclaw Reaches: This land enters tapped.
// {T}: Add {B} or {R}.
// {1}{B}{R}: Until end of turn, this land becomes a 2/2 black and red Elemental creature with "{X}: This creature gets +X/+0 until end of turn." It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(LAVACLAW_REACHES, "Lavaclaw Reaches")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Black, ManaType::Red]))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{R}")],
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".to_string()],
                            set_colors: Some(vec![Color::Black, Color::Red]),
                            set_base_pt: Some((2, 2)),
                            add_abilities: vec![Ability::activated(
                                vec![mana("{X}")],
                                vec![],
                                Effect::Pump {
                                    what: Objects::This,
                                    power: Amount::X,
                                    toughness: Amount::Fixed(0),
                                },
                            )
                            .with_text("{X}: This creature gets +X/+0 until end of turn.")],
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("{1}{B}{R}: Until end of turn, this land becomes a 2/2 black and red Elemental creature with \"{X}: This creature gets +X/+0 until end of turn.\" It's still a land."),
        )
}
