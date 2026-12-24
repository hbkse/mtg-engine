use crate::ids::NEXUS_OF_FATE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Nexus of Fate: Take an extra turn after this one.
// If Nexus of Fate would be put into a graveyard from anywhere, reveal Nexus of Fate and shuffle it into its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NEXUS_OF_FATE, "Nexus of Fate", "{5}{U}{U}")
        // Rules 614.1a / 113.6b: a replacement that works from every zone.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::ShuffleIntoLibrary,
        }))
        .spell(
            vec![],
            // Rule 500.7.
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
        )
}
