use crate::helpers::*;
use crate::ids::FLAWLESS_MANEUVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Flawless Maneuver: If you control a commander, you may cast this spell without paying its mana cost.
// Creatures you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLAWLESS_MANEUVER, "Flawless Maneuver", "{2}{W}")
        // Rules 118.9 / 903.3: an alternative cost of nothing; anyone's
        // commander will do (the ruling).
        .with_ability(free_if_you_control_a_commander())
        .spell(
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Indestructible,
            ),
        )
}
