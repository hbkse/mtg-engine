use crate::ids::CRUMBLE_TO_DUST;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Crumble to Dust: Devoid (This card has no color.)
// Exile target nonbasic land. Search its controller's graveyard, hand, and library for any number of cards with the same name as that land and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUMBLE_TO_DUST, "Crumble to Dust", "{3}{R}")
        .devoid()
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::GraveyardOf(PlayerRef::ControllerOfTarget(0)),
                        CardSource::HandOf(PlayerRef::ControllerOfTarget(0)),
                        CardSource::LibraryOf(PlayerRef::ControllerOfTarget(0)),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any).same_name_as_target(0),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ]),
        )
}
