use crate::helpers::*;
use crate::ids::BLACK_TOM_CASSIDY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Black Tom Cassidy: {T}: Add {G}. If you control another Mutant, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_TOM_CASSIDY,
        "Black Tom Cassidy",
        "{1}{G}",
        &["Mutant", "Villain"],
        1,
        3,
    )
    .legendary()
    // Rule 605.1a: still a mana ability (no target, adds mana).
    .with_ability(tap_mana_ability(Effect::seq(vec![
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        Effect::when(
            you_control_one(ObjectFilter::permanent().subtype("Mutant").other()),
            Effect::gain_life(1),
        ),
    ])))
}
