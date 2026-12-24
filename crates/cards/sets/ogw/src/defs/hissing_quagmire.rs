use crate::helpers::*;
use crate::ids::HISSING_QUAGMIRE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Hissing Quagmire: This land enters tapped.
// {T}: Add {B} or {G}.
// {1}{B}{G}: Until end of turn, this land becomes a 2/2 black and green Elemental creature with deathtouch. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(HISSING_QUAGMIRE, "Hissing Quagmire")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Black, ManaType::Green]))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{G}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_colors: Some(vec![Color::Black, Color::Green]),
                        set_base_pt: Some((2, 2)),
                        add_abilities: vec![Ability::Keyword(Keyword::Deathtouch)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{B}{G}: Until end of turn, this land becomes a 2/2 black and green Elemental creature with deathtouch. It's still a land."),
        )
}
