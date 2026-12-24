use crate::ids::GARRISON_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Garrison Griffin: Flying
// Whenever this creature attacks, target Knight you control gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GARRISON_GRIFFIN, "Garrison Griffin", "{2}{W}", &["Griffin"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Knight").you_control(),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text(
                "Whenever this creature attacks, target Knight you control gains flying until end of turn.",
            ),
        )
}
