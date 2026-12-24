use crate::helpers::*;
use crate::ids::KNIGHT_OF_OLD_BENALIA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Knight of Old Benalia: Suspend 5—{W} (Rather than cast this card from your hand, you may pay {W} and exile it with five time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
// When this creature enters, other creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_OLD_BENALIA,
        "Knight of Old Benalia",
        "{3}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(creatures_you_control().other()),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        })
        .with_text(
            "When this creature enters, other creatures you control get +1/+1 until end of turn.",
        ),
    )
    .suspend(5, "{W}")
}
