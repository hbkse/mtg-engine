use crate::helpers::*;
use crate::ids::DUERGAR_MINE_CAPTAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Duergar Mine-Captain: {1}{R/W}, {Q}: Attacking creatures get +1/+0 until end of turn. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUERGAR_MINE_CAPTAIN,
        "Duergar Mine-Captain",
        "{2}{R/W}",
        &["Dwarf", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R/W}"), Cost::Untap],
            vec![],
            // Only the creatures attacking as this resolves (611.2c).
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().attacking()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{1}{R/W}, {Q}: Attacking creatures get +1/+0 until end of turn."),
    )
}
