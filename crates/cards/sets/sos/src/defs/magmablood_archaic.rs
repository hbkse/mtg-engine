use crate::helpers::*;
use crate::ids::MAGMABLOOD_ARCHAIC;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Magmablood Archaic: Reach, trample
// Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
// Whenever you cast an instant or sorcery spell, creatures you control get +1/+0 until end of turn for each color of mana spent to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGMABLOOD_ARCHAIC,
        "Magmablood Archaic",
        "{2/R}{2/R}{2/R}",
        &["Avatar"],
        2,
        2,
    )
    .with_keywords(&[Reach, Trample])
    .with_ability(converge_counters())
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ColorsOfManaSpentToCast,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, creatures you control get +1/+0 until end of turn for each color of mana spent to cast that spell."),
    )
}
