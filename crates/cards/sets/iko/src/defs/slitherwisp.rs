use crate::helpers::*;
use crate::ids::SLITHERWISP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slitherwisp: Flash
// Whenever you cast another spell that has flash, you draw a card and each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLITHERWISP, "Slitherwisp", "{U}{B}{B}", &["Elemental", "Nightmare"], 3, 2)
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::triggered(
        Trigger::you_cast(ObjectFilter::spell().with_keyword(Keyword::Flash)),
        vec![],
        Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::EachOpponent)]),
    )
    .with_text("Whenever you cast another spell that has flash, you draw a card and each opponent loses 1 life."))
}
