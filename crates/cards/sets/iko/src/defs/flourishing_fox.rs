use crate::helpers::*;
use crate::ids::FLOURISHING_FOX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Flourishing Fox: Whenever you cycle another card, put a +1/+1 counter on this creature.
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLOURISHING_FOX, "Flourishing Fox", "{W}", &["Fox"], 1, 1)
        .with_ability(
            Ability::triggered(you_cycle(), vec![], Effect::plus_one_counters_on_self(1))
                .with_text(
                    "Whenever you cycle another card, put a +1/+1 counter on this creature.",
                ),
        )
        .with_ability(Ability::cycling("{1}"))
}
