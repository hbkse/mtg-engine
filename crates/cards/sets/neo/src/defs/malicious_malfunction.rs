use crate::ids::MALICIOUS_MALFUNCTION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Malicious Malfunction: All creatures get -2/-2 until end of turn. If a creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MALICIOUS_MALFUNCTION, "Malicious Malfunction", "{1}{B}{B}").spell(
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
