use crate::helpers::*;
use crate::ids::THUNDER_TOTEM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Thunder Totem: {T}: Add {W}.
// {1}{W}{W}: This artifact becomes a 2/2 white Spirit artifact creature with flying and first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THUNDER_TOTEM, "Thunder Totem", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}{W}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Spirit".to_string()]),
                        set_colors: Some(vec![Color::White]),
                        set_base_pt: Some((2, 2)),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Flying),
                            Ability::Keyword(Keyword::FirstStrike),
                        ],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}{W}{W}: This artifact becomes a 2/2 white Spirit artifact creature with flying and first strike until end of turn."),
        )
}
