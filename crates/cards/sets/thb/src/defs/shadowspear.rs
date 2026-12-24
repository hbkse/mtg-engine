use crate::helpers::*;
use crate::ids::SHADOWSPEAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Shadowspear: Equipped creature gets +1/+1 and has trample and lifelink.
// {1}: Permanents your opponents control lose hexproof and indestructible until end of turn.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SHADOWSPEAR, "Shadowspear", "{1}", "{2}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
        .with_ability(
            // Rule 611.2c: the permanents affected are fixed as it resolves.
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::Continuous {
                    what: mtg_engine_core::effect::Objects::Matching(
                        ObjectFilter::permanent().opponent_controls(),
                    ),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Hexproof, Keyword::Indestructible],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}: Permanents your opponents control lose hexproof and indestructible until end of turn."),
        )
}
