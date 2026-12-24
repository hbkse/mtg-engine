use crate::ids::SPIRE_MANGLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spire Mangler: Flash
// Flying
// When this creature enters, target creature you control with flying gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRE_MANGLER, "Spire Mangler", "{2}{B}", &["Insect"], 2, 1)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().you_control().with_keyword(Keyword::Flying),
                )],
                Effect::pump(0, 2, 0),
            )
            .with_text("When this creature enters, target creature you control with flying gets +2/+0 until end of turn."),
        )
}
