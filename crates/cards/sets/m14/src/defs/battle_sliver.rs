use crate::ids::BATTLE_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Battle Sliver: Sliver creatures you control get +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTLE_SLIVER, "Battle Sliver", "{4}{R}", &["Sliver"], 3, 3)
        .with_ability(Ability::anthem(
            ObjectFilter::creature().subtype("Sliver").you_control(),
            2,
            0,
        ))
}
