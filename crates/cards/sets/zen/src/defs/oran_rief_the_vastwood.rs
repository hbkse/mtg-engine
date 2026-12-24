use crate::ids::ORAN_RIEF_THE_VASTWOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Oran-Rief, the Vastwood: This land enters tapped.
// {T}: Add {G}.
// {T}: Put a +1/+1 counter on each green creature that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(ORAN_RIEF_THE_VASTWOOD, "Oran-Rief, the Vastwood")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(
                        ObjectFilter::creature()
                            .color(Color::Green)
                            .entered_zone_this_turn(),
                    ),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{T}: Put a +1/+1 counter on each green creature that entered this turn."),
        )
}
