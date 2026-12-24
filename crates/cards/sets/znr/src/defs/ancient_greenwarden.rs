use crate::ids::ANCIENT_GREENWARDEN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Ancient Greenwarden: Reach
// You may play lands from your graveyard.
// If a land entering causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCIENT_GREENWARDEN,
        "Ancient Greenwarden",
        "{4}{G}{G}",
        &["Elemental"],
        5,
        7,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Land),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
        sources: ObjectFilter::permanent().you_control(),
        cause: Some(EventFilter::enters(
            ObjectFilter::permanent().with_type(CardType::Land),
        )),
    }))
}
