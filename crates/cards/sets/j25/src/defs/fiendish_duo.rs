use crate::ids::FIENDISH_DUO;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fiendish Duo: First strike (This creature deals combat damage before creatures without first strike.)
// If a source would deal damage to an opponent, it deals double that damage to that player instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIENDISH_DUO, "Fiendish Duo", "{4}{R}{R}", &["Devil"], 5, 5)
        .with_keywords(&[Keyword::FirstStrike])
        // Rule 614.1a: any source, whoever controls it.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_dealt(
                ObjectFilter::in_zone(FilterZone::Any),
                None,
                Some(Who::Opponent),
            ),
            instead: Instead::Double,
        }))
}
