use crate::helpers::*;
use crate::ids::MULTICLASS_BALDRIC;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Multiclass Baldric: Equipped creature has lifelink if you control a Cleric, deathtouch if you control a Rogue, haste if you control a Warrior, and flying if you control a Wizard.
// As long as you have a full party, prevent all damage that would be dealt to equipped creature.
// Equip {2}
pub fn card() -> CardDefinition {
    let has_if_you_control = |class: &str, keyword: Keyword| {
        Ability::as_long_as(
            control_at_least(ObjectFilter::permanent().subtype(class).you_control(), 1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::equipment(MULTICLASS_BALDRIC, "Multiclass Baldric", "{1}", "{2}")
        .with_ability(has_if_you_control("Cleric", Keyword::Lifelink))
        .with_ability(has_if_you_control("Rogue", Keyword::Deathtouch))
        .with_ability(has_if_you_control("Warrior", Keyword::Haste))
        .with_ability(has_if_you_control("Wizard", Keyword::Flying))
        .with_ability(Ability::as_long_as(
            full_party(),
            StaticAbility::Prevent {
                combat: None,
                to: Some(ObjectFilter::attached()),
                to_player: None,
                from: None,
                amount: PreventionAmount::All,
                then: None,
            },
        ))
}
