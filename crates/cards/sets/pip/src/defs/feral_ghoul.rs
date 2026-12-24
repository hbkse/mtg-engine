use crate::helpers::*;
use crate::ids::FERAL_GHOUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Feral Ghoul: Menace
// Whenever another creature you control dies, put a +1/+1 counter on this creature.
// When this creature dies, each opponent gets a number of rad counters equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FERAL_GHOUL, "Feral Ghoul", "{2}{B}", &["Zombie", "Mutant"], 2, 2)
.with_keywords(&[Keyword::Menace])
.with_ability(
    Ability::triggered(
        Trigger::dies(creatures_you_control().other()),
        vec![],
        Effect::plus_one_counters_on_self(1),
    )
    .with_text("Whenever another creature you control dies, put a +1/+1 counter on this creature."),
)
.with_ability(
    // Rule 608.2h: its power as it last existed on the battlefield.
    Ability::when_dies(Effect::rad_counters(
        PlayerRef::EachOpponent,
        Amount::Quantity { of: Objects::This, what: Quantity::Power },
    ))
    .with_text("When this creature dies, each opponent gets a number of rad counters equal to its power."),
)
}
