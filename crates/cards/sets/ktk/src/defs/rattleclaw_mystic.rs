use crate::helpers::*;
use crate::ids::RATTLECLAW_MYSTIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Rattleclaw Mystic: {T}: Add {G}, {U}, or {R}.
// Morph {2} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, add {G}{U}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RATTLECLAW_MYSTIC,
        "Rattleclaw Mystic",
        "{1}{G}",
        &["Human", "Shaman"],
        2,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: vec![ManaType::Green, ManaType::Blue, ManaType::Red],
            count: 1,
        }),
    ))
    .with_ability(Ability::morph("{2}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Green,
                ManaType::Blue,
                ManaType::Red,
            ])),
        )
        .with_text("When this creature is turned face up, add {G}{U}{R}."),
    )
}
