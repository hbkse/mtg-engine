use crate::ids::STAIN_THE_MIND;
use mtg_engine_core::ability::{EnterChoiceKind, Keyword::Convoke};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Stain the Mind: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Choose a nonland card name. Search target player's graveyard, hand, and library for any number of cards with that name and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STAIN_THE_MIND, "Stain the Mind", "{4}{B}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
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
