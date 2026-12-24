use crate::ids::CHANDRAS_OUTBURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Chandra's Outburst: Chandra's Outburst deals 4 damage to target player or planeswalker.
// Search your library and/or graveyard for a card named Chandra, Bold Pyromancer, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHANDRAS_OUTBURST, "Chandra's Outburst", "{3}{R}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            },
            // Rules 608.2d, 701.23a: the library, the graveyard or both.
            Effect::search_and_or(vec![CardSource::Library, CardSource::Graveyard], |from| {
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .named("Chandra, Bold Pyromancer"),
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
