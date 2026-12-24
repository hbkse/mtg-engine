use crate::helpers::*;
use crate::ids::FIRE_SERVANT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Fire Servant: If a red instant or sorcery spell you control would deal damage, it deals double that damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_SERVANT,
        "Fire Servant",
        "{3}{R}{R}",
        &["Elemental"],
        4,
        3,
    )
    // Rule 614.1a: a replacement effect doubling the damage.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: instant_or_sorcery_spell().color(Color::Red).you_control(),
            opponents_only: false,
            to_player: None,
            combat: None,
        },
        instead: Instead::Double,
    }))
}
