use crate::ids::HORIZON_STONE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Horizon Stone: If you would lose unspent mana, that mana becomes colorless instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HORIZON_STONE, "Horizon Stone", "{5}").with_ability(Ability::Static(
        StaticAbility::Replace {
            event: ProposedEvent::LoseUnspentMana { who: Who::You },
            instead: Instead::BecomeMana(ManaType::Colorless),
        },
    ))
}
