use crate::helpers::*;
use crate::ids::WANDERING_GOBLINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wandering Goblins: Domain — {3}: This creature gets +1/+0 until end of turn for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WANDERING_GOBLINS, "Wandering Goblins", "{2}{R}", &["Goblin", "Warrior"], 0, 3).with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: domain(),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Domain — {3}: This creature gets +1/+0 until end of turn for each basic land type among lands you control."),
    )
}
