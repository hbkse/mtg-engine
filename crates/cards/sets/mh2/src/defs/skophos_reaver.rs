use crate::ids::SKOPHOS_REAVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Skophos Reaver: During your turn, this creature gets +2/+0.
// Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKOPHOS_REAVER,
        "Skophos Reaver",
        "{2}{R}",
        &["Minotaur", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::madness("{1}{R}"))
}
