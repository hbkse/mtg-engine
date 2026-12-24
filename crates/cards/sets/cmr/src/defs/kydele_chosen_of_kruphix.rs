use crate::helpers::*;
use crate::ids::KYDELE_CHOSEN_OF_KRUPHIX;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Kydele, Chosen of Kruphix: {T}: Add {C} for each card you've drawn this turn.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYDELE_CHOSEN_OF_KRUPHIX,
        "Kydele, Chosen of Kruphix",
        "{2}{G}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::ChoiceCounted {
            options: vec![ManaType::Colorless],
            count: Amount::cards_drawn_this_turn(),
        },
    )))
}
