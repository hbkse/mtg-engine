use crate::ids::_70_000_LIGHT_YEARS_FROM_HOME;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// 70,000 Light-Years from Home: Exile target creature or Spacecraft. Its controller may search their library for a basic land card, reveal it, put it into their hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        _70_000_LIGHT_YEARS_FROM_HOME,
        "70,000 Light-Years from Home",
        "{1}{W}",
    )
    .spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with_type(Creature),
            ObjectFilter::permanent().subtype("Spacecraft"),
        ]))],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::basic_land_card_in_library(),
                        1,
                        CardDestination::Hand,
                    )),
                }),
            },
        ]),
    )
}
