use crate::helpers::*;
use crate::ids::GODDRIC_CLOAKED_REVELER;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges};
use mtg_engine_core::target::ObjectFilter;

// Goddric, Cloaked Reveler: Haste
// Celebration — As long as two or more nonland permanents entered the battlefield under your control this turn, Goddric is a Dragon with base power and toughness 4/4, flying, and "{R}: Dragons you control get +1/+0 until end of turn." (He loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GODDRIC_CLOAKED_REVELER,
        "Goddric, Cloaked Reveler",
        "{1}{R}{R}",
        &["Human", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(self_static(
        celebration(),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_subtypes: Some(vec!["Dragon".to_string()]),
                set_base_pt: Some((4, 4)),
                add_abilities: vec![
                    Ability::Keyword(Flying),
                    Ability::activated(
                        vec![mana("{R}")],
                        vec![],
                        pump_all(
                            ObjectFilter::permanent().subtype("Dragon").you_control(),
                            Amount::Fixed(1),
                        ),
                    )
                    .with_text("{R}: Dragons you control get +1/+0 until end of turn."),
                ],
                ..Default::default()
            },
        },
    ))
}
