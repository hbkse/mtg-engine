use crate::helpers::*;
use crate::ids::MUDBUTTON_CLANGER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mudbutton Clanger: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUDBUTTON_CLANGER, "Mudbutton Clanger", "{R}", &["Goblin", "Warrior"], 1, 1)
        .with_ability(kinship(
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
            "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, this creature gets +1/+1 until end of turn.",
        ))
}
