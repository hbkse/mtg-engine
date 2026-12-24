use crate::ids::CRANIAL_EXTRACTION;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Cranial Extraction: Choose a nonland card name. Search target player's graveyard, hand, and library for all cards with that name and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    let search = |from: CardSource, rest: RestDestination| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from,
        filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
        min: 0,
        max: u32::MAX,
        destination: CardDestination::Exile,
        rest,
        together: vec![],
    };
    CardDefinition::sorcery(CRANIAL_EXTRACTION, "Cranial Extraction", "{3}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .owned_by(ControllerFilter::TargetPlayer(0))
                        .chosen_name(),
                )),
                // Rule 701.23b: finding cards in a hidden zone (hand included) is
                // optional; the graveyard above isn't.
                search(
                    CardSource::HandOf(PlayerRef::Target(0)),
                    RestDestination::Stay,
                ),
                search(
                    CardSource::LibraryOf(PlayerRef::Target(0)),
                    RestDestination::ShuffleLibrary,
                ),
            ]),
        )
}
