use crate::helpers::*;
use crate::ids::CANOPY_CRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Canopy Crawler: Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Beast card you reveal in your hand.)
// {T}: Target creature gets +1/+1 until end of turn for each +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANOPY_CRAWLER, "Canopy Crawler", "{3}{G}", &["Beast"], 2, 2)
        .with_ability(Ability::amplify(1))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                pump_by(
                    0,
                    counters_on_this(CounterKind::PlusOnePlusOne),
                    counters_on_this(CounterKind::PlusOnePlusOne),
                ),
            )
            .with_text("{T}: Target creature gets +1/+1 until end of turn for each +1/+1 counter on this creature."),
        )
}
