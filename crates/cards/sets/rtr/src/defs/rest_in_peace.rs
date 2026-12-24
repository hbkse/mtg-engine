use crate::ids::REST_IN_PEACE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rest in Peace: When this enchantment enters, exile all graveyards.
// If a card or token would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REST_IN_PEACE, "Rest in Peace", "{1}{W}")
        .with_ability(
            Ability::when_enters(Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard(),
            )))
            .with_text("When this enchantment enters, exile all graveyards."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any),
            },
            instead: Instead::Exile,
        }))
}
