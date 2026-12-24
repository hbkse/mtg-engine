use crate::helpers::*;
use crate::ids::DIVERGENT_TRANSFORMATIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate, TargetSpec};

// Divergent Transformations: Undaunted (This spell costs {1} less to cast for each opponent.)
// Exile two target creatures. For each of those creatures, its controller reveals cards from the top of their library until they reveal a creature card, puts that card onto the battlefield, then shuffles the rest into their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        DIVERGENT_TRANSFORMATIONS,
        "Divergent Transformations",
        "{6}{R}",
    )
    .with_ability(Ability::undaunted())
    .spell(
        vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // Ruling: in turn order, one after the other, once for each of theirs.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::Repeat {
                    times: count(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among(Objects::named("exiled"))
                            .with(Predicate::LastControlledBy(ControllerFilter::ThatPlayer)),
                    ),
                    effect: Box::new(Effect::RevealUntil {
                        player: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::ShuffleLibrary,
                        count: None,
                        choose: None,
                    }),
                }),
            },
        ]),
    )
}
