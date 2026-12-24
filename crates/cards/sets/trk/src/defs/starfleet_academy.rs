use crate::helpers::*;
use crate::ids::STARFLEET_ACADEMY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Colorless;

// Starfleet Academy: {T}: Add {C}.
// Federation — {5}, {T}: Choose a color. Add an amount of mana of that color equal to the number of creature types among non-Borg creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(STARFLEET_ACADEMY, "Starfleet Academy")
        .legendary()
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{5}"), Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control().not_subtype("Borg")),
                    what: Aggregate::DistinctSubtypes(CardType::Creature),
                },
            }),
        ))
}
