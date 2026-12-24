use crate::ids::LLANOWAR_REBORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Llanowar Reborn: This land enters tapped.
// {T}: Add {G}.
// Graft 1 (This land enters with a +1/+1 counter on it. Whenever a creature enters, you may move a +1/+1 counter from this land onto it.)
pub fn card() -> CardDefinition {
    CardDefinition::land(LLANOWAR_REBORN, "Llanowar Reborn")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .graft(1)
}
