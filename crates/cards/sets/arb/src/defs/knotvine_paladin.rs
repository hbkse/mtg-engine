use crate::helpers::*;
use crate::ids::KNOTVINE_PALADIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Knotvine Paladin: Whenever this creature attacks, it gets +1/+1 until end of turn for each untapped creature you control.
pub fn card() -> CardDefinition {
    let untapped = || count(creatures_you_control().tapped(false));
    CardDefinition::creature(KNOTVINE_PALADIN, "Knotvine Paladin", "{G}{W}", &["Human", "Knight"], 2, 2).with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: untapped(),
            toughness: untapped(),
        })
        .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn for each untapped creature you control."),
    )
}
