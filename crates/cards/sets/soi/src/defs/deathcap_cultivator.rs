use crate::helpers::*;
use crate::ids::DEATHCAP_CULTIVATOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Deathcap Cultivator: {T}: Add {B} or {G}.
// Delirium — This creature has deathtouch as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHCAP_CULTIVATOR,
        "Deathcap Cultivator",
        "{1}{G}",
        &["Human", "Druid"],
        2,
        1,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&[
        ManaType::Black,
        ManaType::Green,
    ]))
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
        },
    ))
}
