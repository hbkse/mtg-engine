use crate::helpers::*;
use crate::ids::TAMIYOS_LOGBOOK;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tamiyo's Logbook: {5}{U}, {T}: Draw a card. This ability costs {1} less to activate for each other artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TAMIYOS_LOGBOOK, "Tamiyo's Logbook", "{2}{U}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::Activated(ActivatedAbility {
                costs_less: Some(count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                )),
                ..ActivatedAbility::new(vec![mana("{5}{U}"), Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("{5}{U}, {T}: Draw a card. This ability costs {1} less to activate for each other artifact you control."),
        )
}
