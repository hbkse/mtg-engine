use crate::helpers::*;
use crate::ids::DEIFICATION;
use mtg_engine_core::ability::{
    Ability, EnterChoiceKind, Instead, Keyword, ProposedEvent, StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Deification: As this enchantment enters, choose a planeswalker type.
// Planeswalkers you control of the chosen type have hexproof.
// As long as you control a creature, if damage dealt to a planeswalker you control of the chosen type would result in all loyalty counters on it being removed, instead all but one of those counters are removed.
pub fn card() -> CardDefinition {
    let chosen = || planeswalkers_you_control().chosen_type();
    CardDefinition::enchantment(DEIFICATION, "Deification", "{1}{W}")
        // Rules 614.12a, 205.3j.
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::PlaneswalkerType))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: chosen(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        }))
        // Rules 614.1a, 120.3c: the damage is dealt in full; only the
        // counters it removes change.
        .with_ability(Ability::as_long_as(
            control_at_least(ObjectFilter::creature(), 1),
            StaticAbility::Replace {
                event: ProposedEvent::DamageDealt {
                    source: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any),
                    opponents_only: false,
                    combat: None,
                    to: Some(chosen()),
                    to_player: None,
                },
                instead: Instead::RemovesAllButCounters(1),
            },
        ))
}
