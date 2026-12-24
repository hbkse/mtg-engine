use crate::helpers::*;
use crate::ids::WATERBENDING_SCROLL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Waterbending Scroll: {6}, {T}: Draw a card. This ability costs {1} less to activate for each Island you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WATERBENDING_SCROLL, "Waterbending Scroll", "{1}{U}").with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(count(ObjectFilter::permanent().subtype("Island").you_control())),
            ..ActivatedAbility::new(vec![mana("{6}"), Cost::Tap], vec![], Effect::draw(1))
        })
        .with_text("{6}, {T}: Draw a card. This ability costs {1} less to activate for each Island you control."),
    )
}
