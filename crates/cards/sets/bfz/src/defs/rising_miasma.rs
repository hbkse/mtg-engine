use crate::ids::RISING_MIASMA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rising Miasma: All creatures get -2/-2 until end of turn.
// Awaken 3—{5}{B}{B} (If you cast this spell for {5}{B}{B}, also put three +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISING_MIASMA, "Rising Miasma", "{3}{B}")
        .spell(
            vec![],
            // Rule 611.2c: the creatures on the battlefield as it resolves.
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        )
        .awaken(3, "{5}{B}{B}")
}
