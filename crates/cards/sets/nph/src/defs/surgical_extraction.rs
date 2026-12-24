use crate::ids::SURGICAL_EXTRACTION;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Surgical Extraction: ({B/P} can be paid with either {B} or 2 life.)
// Choose target card in a graveyard other than a basic land card. Search its owner's graveyard, hand, and library for any number of cards with the same name as that card and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURGICAL_EXTRACTION, "Surgical Extraction", "{B/P}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().except(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
            ),
        )],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Several(vec![
                CardSource::GraveyardOf(PlayerRef::OwnerOfTarget(0)),
                CardSource::HandOf(PlayerRef::OwnerOfTarget(0)),
                CardSource::LibraryOf(PlayerRef::OwnerOfTarget(0)),
            ]),
            filter: ObjectFilter::in_zone(FilterZone::Any).same_name_as_target(0),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::Exile,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    )
}
