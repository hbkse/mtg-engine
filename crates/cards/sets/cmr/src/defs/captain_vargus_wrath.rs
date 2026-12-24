use crate::ids::CAPTAIN_VARGUS_WRATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Captain Vargus Wrath: Whenever Captain Vargus Wrath attacks, Pirates you control get +1/+1 until end of turn for each time you've cast a commander from the command zone this game.
pub fn card() -> CardDefinition {
    // Rule 903.3: outside a Commander game no card is a commander, so this
    // counts none.
    let commander_casts = || Amount::CountEvents {
        event: EventFilter::cast(Who::You, ObjectFilter::spell().commander())
            .from(FilterZone::Command),
        window: Window::ThisGame,
    };
    CardDefinition::creature(CAPTAIN_VARGUS_WRATH, "Captain Vargus Wrath", "{U}{R}", &["Orc", "Pirate"], 1, 1)
    .legendary()
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::Matching(ObjectFilter::permanent().subtype("Pirate").you_control()),
            power: commander_casts(),
            toughness: commander_casts(),
        })
        .with_text("Whenever Captain Vargus Wrath attacks, Pirates you control get +1/+1 until end of turn for each time you've cast a commander from the command zone this game."),
    )
}
