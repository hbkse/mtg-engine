use crate::helpers::*;
use crate::ids::XANTHIC_STATUE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Xanthic Statue: {5}: Until end of turn, this artifact becomes an 8/8 Golem artifact creature with trample.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(XANTHIC_STATUE, "Xanthic Statue", "{8}").with_ability(
        Ability::activated(
            vec![mana("{5}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_subtypes: Some(strings(&["Golem"])),
                    set_base_pt: Some((8, 8)),
                    add_abilities: vec![Ability::Keyword(Keyword::Trample)],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{5}: Until end of turn, this artifact becomes an 8/8 Golem artifact creature with trample."),
    )
}
