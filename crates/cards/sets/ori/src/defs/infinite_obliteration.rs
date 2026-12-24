use crate::ids::INFINITE_OBLITERATION;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Infinite Obliteration: Choose a creature card name. Search target opponent's graveyard, hand, and library for any number of cards with that name and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INFINITE_OBLITERATION, "Infinite Obliteration", "{1}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::CreatureCardName),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::GraveyardOf(PlayerRef::Target(0)),
                    CardSource::HandOf(PlayerRef::Target(0)),
                    CardSource::LibraryOf(PlayerRef::Target(0)),
                ]),
                filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ]),
    )
}
