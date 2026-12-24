use crate::helpers::*;
use crate::ids::MAULAR_THE_NEXT_EVOLUTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Maular, the Next Evolution: Rulebreaker — A deck with this commander can have creature cards with mana value 7 or greater of any color identity and any basic land cards.
// Whenever a creature you control with mana value 7 or greater attacks, double its power and toughness until end of turn.
// No game here has a commander (rule 903.3), so Rulebreaker does nothing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAULAR_THE_NEXT_EVOLUTION,
        "Maular, the Next Evolution",
        "{5}{G}{G}",
        &["Dinosaur", "Mutant"],
        10,
        10,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().min_mana_value(7)),
            vec![],
            Effect::double_power_toughness(Objects::Triggering),
        )
        .with_text("Whenever a creature you control with mana value 7 or greater attacks, double its power and toughness until end of turn."),
    )
}
