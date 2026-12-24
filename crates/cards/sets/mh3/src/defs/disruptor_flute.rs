use crate::ids::DISRUPTOR_FLUTE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Disruptor Flute: Flash
// As this artifact enters, choose a card name.
// Spells with the chosen name cost {3} more to cast.
// Activated abilities of sources with the chosen name can't be activated unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DISRUPTOR_FLUTE, "Disruptor Flute", "{2}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CardName))
        // Rule 601.2f.
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().chosen_name(),
            amount: 3,
        }))
        .with_ability(Ability::Static(
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any).chosen_name())
                .except_mana_abilities(),
        ))
}
