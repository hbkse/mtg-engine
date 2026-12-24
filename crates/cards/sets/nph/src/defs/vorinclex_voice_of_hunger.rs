use crate::ids::VORINCLEX_VOICE_OF_HUNGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vorinclex, Voice of Hunger: Trample
// Whenever you tap a land for mana, add one mana of any type that land produced.
// Whenever an opponent taps a land for mana, that land doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORINCLEX_VOICE_OF_HUNGER,
        "Vorinclex, Voice of Hunger",
        "{6}{G}{G}",
        &["Phyrexian", "Praetor"],
        7,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        // Rule 605.1b: a triggered mana ability.
        Ability::triggered(
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            vec![],
            Effect::produce(ManaProduce::OneOfTypesProduced),
        )
        .with_text("Whenever you tap a land for mana, add one mana of any type that land produced."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls(),
            ),
            vec![],
            Effect::doesnt_untap_during_next_untap_step(Objects::Triggering, None),
        )
        .with_text("Whenever an opponent taps a land for mana, that land doesn't untap during its controller's next untap step."),
    )
}
