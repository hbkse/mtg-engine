use crate::helpers::*;
use crate::ids::AHN_CROP_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// You may exert this creature as it attacks. When you do, untap all other creatures you control. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AHN_CROP_CHAMPION,
        "Ahn-Crop Champion",
        "{2}{G}{W}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            Effect::Untap(Objects::Matching(creatures_you_control().other())),
        )
        .with_text("When you do, untap all other creatures you control."),
    )
}
