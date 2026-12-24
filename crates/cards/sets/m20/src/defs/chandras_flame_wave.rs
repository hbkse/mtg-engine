use crate::ids::CHANDRAS_FLAME_WAVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Chandra's Flame Wave: Chandra's Flame Wave deals 2 damage to target player and each creature that player controls. Search your library and/or graveyard for a card named Chandra, Flame's Fury, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHANDRAS_FLAME_WAVE, "Chandra's Flame Wave", "{3}{R}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Target(0),
                    DamageTo::Each(ObjectFilter::creature().controlled_by_target(0)),
                ]),
                amount: Amount::Fixed(2),
            },
            // Rules 608.2d, 701.23a: the library, the graveyard or both;
            // only a library searched is shuffled.
            Effect::search_and_or(vec![CardSource::Library, CardSource::Graveyard], |from| {
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any).named("Chandra, Flame's Fury"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                }
            }),
        ]),
    )
}
