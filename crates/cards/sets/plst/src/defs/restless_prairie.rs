use crate::helpers::*;
use crate::ids::RESTLESS_PRAIRIE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Restless Prairie: This land enters tapped.
// {T}: Add {G} or {W}.
// {2}{G}{W}: This land becomes a 3/3 green and white Llama creature until end of turn. It's still a land.
// Whenever this land attacks, other creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_PRAIRIE, "Restless Prairie")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Green, ManaType::White]))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}{W}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Llama".into()],
                        set_colors: Some(vec![Color::Green, Color::White]),
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}{G}{W}: This land becomes a 3/3 green and white Llama creature until end of turn. It's still a land."),
        )
        .with_ability(
            Ability::when_attacks(Effect::Pump {
                what: Objects::Matching(creatures_you_control().other()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            })
            .with_text("Whenever this land attacks, other creatures you control get +1/+1 until end of turn."),
        )
}
