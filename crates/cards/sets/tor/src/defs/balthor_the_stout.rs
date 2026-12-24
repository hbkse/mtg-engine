use crate::helpers::*;
use crate::ids::BALTHOR_THE_STOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Balthor the Stout: Other Barbarian creatures get +1/+1.
// {R}: Another target Barbarian creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    let barbarian = || ObjectFilter::creature().subtype("Barbarian");
    CardDefinition::creature(
        BALTHOR_THE_STOUT,
        "Balthor the Stout",
        "{1}{R}{R}",
        &["Dwarf", "Barbarian"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::anthem(barbarian().other(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::object(barbarian()).other()],
            Effect::pump(0, 1, 0),
        )
        .with_text("{R}: Another target Barbarian creature gets +1/+0 until end of turn."),
    )
}
