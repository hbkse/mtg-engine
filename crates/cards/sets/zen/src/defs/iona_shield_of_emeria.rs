use crate::ids::IONA_SHIELD_OF_EMERIA;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Iona, Shield of Emeria: Flying
// As Iona enters, choose a color.
// Your opponents can't cast spells of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IONA_SHIELD_OF_EMERIA,
        "Iona, Shield of Emeria",
        "{6}{W}{W}{W}",
        &["Angel"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell().chosen_color(),
        casters: Who::Opponent,
    }))
}
