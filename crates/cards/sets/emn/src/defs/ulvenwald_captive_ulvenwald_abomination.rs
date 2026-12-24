use crate::helpers::*;
use crate::ids::ULVENWALD_CAPTIVE_ULVENWALD_ABOMINATION;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Ulvenwald Captive: Defender
// {T}: Add {G}.
// {5}{G}{G}: Transform this creature.
// // Ulvenwald Abomination: {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULVENWALD_CAPTIVE_ULVENWALD_ABOMINATION,
        "Ulvenwald Captive",
        "{1}{G}",
        &["Werewolf", "Horror"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::add_mana(ManaType::Green),
    ))
    .with_ability(transform_this_creature("{5}{G}{G}"))
    .with_back_face(
        CardDefinition::creature(
            ULVENWALD_CAPTIVE_ULVENWALD_ABOMINATION,
            "Ulvenwald Abomination",
            "",
            &["Eldrazi", "Werewolf"],
            4,
            6,
        )
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(mtg_engine_core::effect::ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
            ])),
        )),
    )
}
