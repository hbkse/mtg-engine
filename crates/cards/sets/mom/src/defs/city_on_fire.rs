use crate::ids::CITY_ON_FIRE;
use mtg_engine_core::ability::{Ability, Instead, Keyword::Convoke, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// City on Fire: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// If a source you control would deal damage to a permanent or player, it deals triple that damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CITY_ON_FIRE, "City on Fire", "{5}{R}{R}{R}")
        .with_keywords(&[Convoke])
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                opponents_only: false,
                to_player: None,
                combat: None,
            },
            instead: Instead::Triple,
        }))
}
