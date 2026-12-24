use crate::helpers::*;
use crate::ids::TAH_CROP_ELITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Flying
// You may exert this creature as it attacks. When you do, creatures you control get +1/+1 until end of turn. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAH_CROP_ELITE,
        "Tah-Crop Elite",
        "{3}{W}",
        &["Bird", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("When you do, creatures you control get +1/+1 until end of turn."),
    )
}
