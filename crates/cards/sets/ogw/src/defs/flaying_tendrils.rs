use crate::ids::FLAYING_TENDRILS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flaying Tendrils: Devoid (This card has no color.)
// All creatures get -2/-2 until end of turn. If a creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAYING_TENDRILS, "Flaying Tendrils", "{1}{B}{B}")
        .devoid()
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature()),
                    power: Amount::Fixed(-2),
                    toughness: Amount::Fixed(-2),
                },
                // Rules 614.1a, 611.2c: a replacement effect for the rest of the
                // turn, covering creatures that arrive later too.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::PutIntoGraveyard {
                        what: ObjectFilter::creature(),
                    },
                    instead: Instead::Exile,
                })]),
            ]),
        )
}
