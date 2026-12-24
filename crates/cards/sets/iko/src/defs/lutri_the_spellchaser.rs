use crate::helpers::*;
use crate::ids::LUTRI_THE_SPELLCHASER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mechanics::companion::CompanionCondition;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec, Together};

// Lutri, the Spellchaser: Companion — Each nonland card in your starting deck has a different name. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// Flash
// When Lutri enters, if you cast it, copy target instant or sorcery spell you control. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUTRI_THE_SPELLCHASER,
        "Lutri, the Spellchaser",
        "{1}{U/R}{U/R}",
        &["Elemental", "Otter"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::companion(CompanionCondition::Together {
        cards: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
        together: Together::DifferentNames,
    }))
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
            Effect::copy_spell(0),
        )
        .with_text("When Lutri enters, if you cast it, copy target instant or sorcery spell you control. You may choose new targets for the copy."),
    )
}
