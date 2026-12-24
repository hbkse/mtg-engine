use crate::helpers::*;
use crate::ids::QIQIRN_MERCHANT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Qiqirn Merchant: {1}, {T}: Draw a card, then discard a card.
// {7}, {T}, Sacrifice this creature: Draw three cards. This ability costs {1} less to activate for each Town you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QIQIRN_MERCHANT,
        "Qiqirn Merchant",
        "{2}{U}",
        &["Beast", "Citizen"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], loot())
            .with_text("{1}, {T}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(count(ObjectFilter::permanent().subtype("Town").you_control())),
            ..ActivatedAbility::new(
                vec![mana("{7}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                mtg_engine_core::effect::Effect::draw(3),
            )
        })
        .with_text("{7}, {T}, Sacrifice this creature: Draw three cards. This ability costs {1} less to activate for each Town you control."),
    )
}
