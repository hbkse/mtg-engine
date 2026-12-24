use crate::ids::ABANDONED_SARCOPHAGUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
// You may cast spells that have a cycling ability from your graveyard.
// If a card that has a cycling ability would be put into your graveyard from anywhere and it wasn't cycled, exile it instead.
pub fn card() -> CardDefinition {
    let with_cycling = |filter: ObjectFilter| {
        filter
            .you_own()
            .with_keyword_ability(KeywordAbility::Cycling, true)
    };
    CardDefinition::artifact(ABANDONED_SARCOPHAGUS, "Abandoned Sarcophagus", "{3}")
        // Rule 601.3.
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            filter: with_cycling(ObjectFilter::card_in_graveyard()),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }))
        // Rules 614.1a / 702.29a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: with_cycling(ObjectFilter::in_zone(FilterZone::Any)).being_cycled(false),
            },
            instead: Instead::Exile,
        }))
}
