use crate::ids::SWIFT_SILENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Swift Silence: Counter all other spells. Draw a card for each spell countered this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWIFT_SILENCE, "Swift Silence", "{2}{W}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::counter_all(Some(ObjectFilter::spell().other()), None).named("countered"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("countered"),
            },
        ]),
    )
}
