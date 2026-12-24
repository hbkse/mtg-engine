use crate::helpers::*;
use crate::ids::GRUUL_WAR_PLOW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Gruul War Plow: Creatures you control have trample.
// {1}{R}{G}: This artifact becomes a 4/4 Juggernaut artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRUUL_WAR_PLOW, "Gruul War Plow", "{4}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Trample))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}{G}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Juggernaut".into()]),
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{R}{G}: This artifact becomes a 4/4 Juggernaut artifact creature until end of turn."),
        )
}
