use crate::helpers::*;
use crate::ids::MOURNWHELK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Mournwhelk: When this creature enters, target player discards two cards.
// Evoke {3}{B} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOURNWHELK, "Mournwhelk", "{6}{B}", &["Elemental"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                discard_for(2, PlayerRef::Target(0)),
            )
            .with_text("When this creature enters, target player discards two cards."),
        )
        .evoke("{3}{B}")
}
