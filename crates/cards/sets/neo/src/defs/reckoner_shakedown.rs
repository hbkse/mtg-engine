use crate::helpers::*;
use crate::ids::RECKONER_SHAKEDOWN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Reckoner Shakedown: Target opponent reveals their hand. You may choose a nonland card from it. If you do, that player discards that card. If you don't, put two +1/+1 counters on a creature or Vehicle you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECKONER_SHAKEDOWN, "Reckoner Shakedown", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // Rules 701.20a, 701.9a: revealed, then discarded.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            // "If you don't": no card was discarded during this resolution.
            Effect::when(
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::named("taken"),
                    filter: ObjectFilter::in_zone(FilterZone::Any),
                })),
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        creature_or_vehicle().you_control(),
                        1,
                    )
                    .named("chosen"),
                    plus_one(Objects::named("chosen"), 2),
                ]),
            ),
        ]),
    )
}
