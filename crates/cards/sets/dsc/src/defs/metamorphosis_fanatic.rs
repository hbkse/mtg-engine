use crate::helpers::*;
use crate::ids::METAMORPHOSIS_FANATIC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Metamorphosis Fanatic: Lifelink
// When this creature enters, return up to one target creature card from your graveyard to the battlefield with a lifelink counter on it.
// Miracle {1}{B} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METAMORPHOSIS_FANATIC,
        "Metamorphosis Fanatic",
        "{4}{B}{B}",
        &["Human", "Cleric"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
            Effect::put_onto_battlefield(Objects::Target(0))
                .with_entry_counters(named("lifelink"), Amount::Fixed(1)),
        )
        .with_text("When this creature enters, return up to one target creature card from your graveyard to the battlefield with a lifelink counter on it."),
    )
    .with_ability(Ability::miracle("{1}{B}"))
}
