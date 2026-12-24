use crate::ids::FESTERING_MARCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Festering March: Creatures your opponents control get -1/-1 until end of turn. Exile Festering March with three time counters on it.
// Suspend 3—{2}{B} (Rather than cast this card from your hand, you may pay {2}{B} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FESTERING_MARCH, "Festering March", "{3}{B}{B}")
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 611.2c: the creatures as it resolves.
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().opponent_controls()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
                Effect::exile_with_time_counters(Objects::This, 3),
            ]),
        )
        .suspend(3, "{2}{B}")
}
