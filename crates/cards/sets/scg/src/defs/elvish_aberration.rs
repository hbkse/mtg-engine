use crate::helpers::*;
use crate::ids::ELVISH_ABERRATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Elvish Aberration: {T}: Add {G}{G}{G}.
// Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_ABERRATION,
        "Elvish Aberration",
        "{5}{G}",
        &["Elf", "Mutant"],
        4,
        5,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Green,
            ManaType::Green,
            ManaType::Green,
        ])),
    ))
    .with_ability(Ability::typecycling("Forest", "{2}"))
}
