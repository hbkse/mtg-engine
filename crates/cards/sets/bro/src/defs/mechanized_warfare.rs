use crate::ids::MECHANIZED_WARFARE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mechanized Warfare: If a red or artifact source you control would deal damage to an opponent or a permanent an opponent controls, it deals that much damage plus 1 instead.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::enchantment(MECHANIZED_WARFARE, "Mechanized Warfare", "{1}{R}{R}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: any().you_control().any_of(vec![
                    any().color(Color::Red),
                    any().with_type(CardType::Artifact),
                ]),
                opponents_only: true,
                to_player: None,
                combat: None,
            },
            instead: Instead::plus(1),
        }),
    )
}
