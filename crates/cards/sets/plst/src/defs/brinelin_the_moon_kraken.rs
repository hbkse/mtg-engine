use crate::helpers::*;
use crate::ids::BRINELIN_THE_MOON_KRAKEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brinelin, the Moon Kraken: When Brinelin enters and whenever you cast a spell with mana value 6 or greater, you may return target nonland permanent to its owner's hand.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRINELIN_THE_MOON_KRAKEN,
        "Brinelin, the Moon Kraken",
        "{6}{U}{U}",
        &["Kraken"],
        6,
        8,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::you_cast(ObjectFilter::spell().min_mana_value(6)),
            ]),
            vec![TargetSpec::object(nonland_permanent())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When Brinelin enters and whenever you cast a spell with mana value 6 or greater, you may return target nonland permanent to its owner's hand."),
    )
}
