use crate::ids::SULFURIC_VAPORS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sulfuric Vapors: If a red spell would deal damage to a permanent or player, it deals that much damage plus 1 to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SULFURIC_VAPORS, "Sulfuric Vapors", "{3}{R}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::spell().color(Color::Red),
                opponents_only: false,
                combat: None,
                to: None,
                to_player: None,
            },
            instead: Instead::plus(1),
        }),
    )
}
