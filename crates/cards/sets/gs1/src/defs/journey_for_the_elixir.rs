use crate::ids::JOURNEY_FOR_THE_ELIXIR;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Journey for the Elixir: Search your library and graveyard for a basic land card and a card named Jiang Yanggu, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let yanggu = || ObjectFilter::in_zone(FilterZone::Any).named("Jiang Yanggu");
    let basic = || {
        ObjectFilter::in_zone(FilterZone::Any)
            .with_type(CardType::Land)
            .supertype(Supertype::Basic)
    };
    CardDefinition::sorcery(JOURNEY_FOR_THE_ELIXIR, "Journey for the Elixir", "{2}{G}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Several(vec![CardSource::Library, CardSource::Graveyard]),
            filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![basic(), yanggu()]),
            min: 0,
            max: 2,
            destination: CardDestination::Hand,
            rest: RestDestination::ShuffleLibrary,
            together: vec![Together::EachMatchesADifferent(vec![basic(), yanggu()])],
        },
    )
}
