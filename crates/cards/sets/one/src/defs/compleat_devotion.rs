use crate::ids::COMPLEAT_DEVOTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Compleat Devotion: Target creature you control gets +2/+2 until end of turn. If that creature has toxic, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMPLEAT_DEVOTION, "Compleat Devotion", "{1}{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().with_toxic(),
                },
                Effect::draw(1),
            ),
        ]),
    )
}
