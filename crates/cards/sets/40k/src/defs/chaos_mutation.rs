use crate::helpers::*;
use crate::ids::CHAOS_MUTATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate, TargetSpec};

// Chaos Mutation: Exile any number of target creatures controlled by different players. For each creature exiled this way, its controller reveals cards from the top of their library until they reveal a creature card, puts that card onto the battlefield, then puts the rest on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    // The creatures exiled this way that the player last controlled and
    // hasn't revealed cards for yet.
    let left = || {
        ObjectFilter::in_zone(FilterZone::Any)
            .among(Objects::named("exiled"))
            .with(Predicate::LastControlledBy(ControllerFilter::ThatPlayer))
            .other_than(Objects::named("considered"))
    };
    let consider = Effect::choose_objects(PlayerRef::ThatPlayer, left(), 1).joining("considered");
    let reveal = Effect::RevealUntil {
        player: PlayerRef::ThatPlayer,
        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
        destination: CardDestination::Battlefield,
        rest: RestDestination::BottomOfLibraryRandomOrder,
        count: None,
        choose: None,
    };
    CardDefinition::instant(CHAOS_MUTATION, "Chaos Mutation", "{3}{U}{R}").spell(
        // Rule 601.2c: no two targets controlled by the same player.
        vec![TargetSpec::creature().one_per_controller()],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::RepeatWhile {
                    effect: Box::new(Effect::seq(vec![consider, reveal])),
                    condition: one_exists(left()),
                }),
            },
        ]),
    )
}
