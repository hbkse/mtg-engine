use crate::ids::ANCIENT_VENDETTA;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ancient Vendetta: Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards with that name and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANCIENT_VENDETTA, "Ancient Vendetta", "{3}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::CardName),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::GraveyardOf(PlayerRef::Target(0)),
                    CardSource::HandOf(PlayerRef::Target(0)),
                    CardSource::LibraryOf(PlayerRef::Target(0)),
                ]),
                filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                min: 0,
                max: 4,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ]),
    )
}
