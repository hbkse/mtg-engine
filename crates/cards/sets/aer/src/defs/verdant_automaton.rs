use crate::helpers::*;
use crate::ids::VERDANT_AUTOMATON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Verdant Automaton: {3}{G}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERDANT_AUTOMATON,
        "Verdant Automaton",
        "{2}",
        &["Construct"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("{3}{G}: Put a +1/+1 counter on this creature."),
    )
}
