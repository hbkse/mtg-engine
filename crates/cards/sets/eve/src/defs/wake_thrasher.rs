use crate::ids::WAKE_THRASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wake Thrasher: Whenever a permanent you control becomes untapped, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAKE_THRASHER, "Wake Thrasher", "{2}{U}", &["Merfolk", "Soldier"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::becomes_untapped(ObjectFilter::permanent().you_control()),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a permanent you control becomes untapped, this creature gets +1/+1 until end of turn."),
        )
}
