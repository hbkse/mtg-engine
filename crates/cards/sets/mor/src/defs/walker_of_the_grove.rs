use crate::helpers::*;
use crate::ids::WALKER_OF_THE_GROVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Walker of the Grove: When this creature leaves the battlefield, create a 4/4 green Elemental creature token.
// Evoke {4}{G} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALKER_OF_THE_GROVE,
        "Walker of the Grove",
        "{6}{G}{G}",
        &["Elemental"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens(token("mor", token_ids::ELEMENTAL_4_4_GREEN), 1),
        )
        .with_text("When this creature leaves the battlefield, create a 4/4 green Elemental creature token."),
    )
    .evoke("{4}{G}")
}
