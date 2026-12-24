use crate::helpers::*;
use crate::ids::WANDERING_FUMAROLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Wandering Fumarole: This land enters tapped.
// {T}: Add {U} or {R}.
// {2}{U}{R}: Until end of turn, this land becomes a 1/4 blue and red Elemental creature with "{0}: Switch this creature's power and toughness until end of turn." It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(WANDERING_FUMAROLE, "Wandering Fumarole")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Blue, ManaType::Red]))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}{R}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_colors: Some(vec![Color::Blue, Color::Red]),
                        set_base_pt: Some((1, 4)),
                        add_abilities: vec![Ability::activated(
                            vec![mana("{0}")],
                            vec![],
                            Effect::until_end_of_turn(
                                Objects::This,
                                ContinuousEffectKind::SwitchPowerToughness,
                            ),
                        )
                        .with_text("{0}: Switch this creature's power and toughness until end of turn.")],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}{U}{R}: Until end of turn, this land becomes a 1/4 blue and red Elemental creature with \"{0}: Switch this creature's power and toughness until end of turn.\" It's still a land."),
        )
}
