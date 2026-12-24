use crate::helpers::*;
use crate::ids::INTREPID_TRUFFLESNOUT_GO_HOG_WILD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Intrepid Trufflesnout: Whenever this creature attacks alone, create a Food token.
// // Go Hog Wild: Target creature gets +2/+2 until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTREPID_TRUFFLESNOUT_GO_HOG_WILD,
        "Intrepid Trufflesnout",
        "{1}{G}",
        &["Boar"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens(token("woe", token_ids::FOOD), 1),
        )
        .with_text("Whenever this creature attacks alone, create a Food token."),
    )
    .with_adventure(
        CardDefinition::instant(INTREPID_TRUFFLESNOUT_GO_HOG_WILD, "Go Hog Wild", "{1}{G}")
            .with_subtypes(&["Adventure"])
            .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
    )
}
