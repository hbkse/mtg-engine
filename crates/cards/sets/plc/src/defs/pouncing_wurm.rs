use crate::helpers::*;
use crate::ids::POUNCING_WURM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Pouncing Wurm: Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
// If this creature was kicked, it enters with three +1/+1 counters on it and with haste.
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(POUNCING_WURM, "Pouncing Wurm", "{3}{G}", &["Wurm"], 3, 3)
        .with_ability(Ability::kicker("{2}{G}"));
    enters_kicked_with(
        card,
        Condition::Kicked,
        Amount::Fixed(3),
        Ability::Keyword(Keyword::Haste),
    )
}
