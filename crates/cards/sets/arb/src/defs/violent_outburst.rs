use crate::helpers::*;
use crate::ids::VIOLENT_OUTBURST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Violent Outburst: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIOLENT_OUTBURST, "Violent Outburst", "{1}{R}{G}")
        .with_ability(Ability::cascade())
        .spell(vec![], pump_team(1, 0))
}
