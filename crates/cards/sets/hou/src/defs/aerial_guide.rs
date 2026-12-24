use crate::ids::AERIAL_GUIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aerial Guide: Flying
// Whenever this creature attacks, another target attacking creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AERIAL_GUIDE, "Aerial Guide", "{2}{U}", &["Drake"], 2, 2).with_keywords(&[Keyword::Flying]).with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever this creature attacks, another target attacking creature gains flying until end of turn."),
    )
}
