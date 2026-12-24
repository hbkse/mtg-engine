use crate::ids::NEF_CROP_ENTANGLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// You may exert this creature as it attacks. When you do, it gets +1/+2 until end of turn. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEF_CROP_ENTANGLER,
        "Nef-Crop Entangler",
        "{1}{R}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("When you do, it gets +1/+2 until end of turn."),
    )
}
