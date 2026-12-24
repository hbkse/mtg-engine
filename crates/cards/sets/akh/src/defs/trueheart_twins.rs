use crate::helpers::*;
use crate::ids::TRUEHEART_TWINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// You may exert this creature as it attacks. (It won't untap during your next untap step.)
// Whenever you exert a creature, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUEHEART_TWINS,
        "Trueheart Twins",
        "{4}{R}",
        &["Jackal", "Warrior"],
        4,
        4,
    )
    .with_ability(Ability::exert_as_it_attacks())
    .with_ability(
        Ability::triggered(
            Trigger::exerts(Who::You),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text(
            "Whenever you exert a creature, creatures you control get +1/+0 until end of turn.",
        ),
    )
}
