use crate::ids::RELIEF_CAPTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Relief Captain: When this creature enters, support 3. (Put a +1/+1 counter on each of up to three other target creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELIEF_CAPTAIN,
        "Relief Captain",
        "{2}{W}{W}",
        &["Kor", "Knight", "Ally"],
        3,
        2,
    )
    // Rule 701.41a.
    .with_ability(Ability::support_on_enter(3))
}
