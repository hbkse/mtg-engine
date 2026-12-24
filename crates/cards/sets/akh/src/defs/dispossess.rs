use crate::ids::DISPOSSESS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Choose an artifact card name. Search target opponent's graveyard, hand, and library for any number of cards with the chosen name and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISPOSSESS, "Dispossess", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::ArtifactCardName),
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
