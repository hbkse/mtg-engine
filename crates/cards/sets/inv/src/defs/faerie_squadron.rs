use crate::helpers::*;
use crate::ids::FAERIE_SQUADRON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Faerie Squadron: Kicker {3}{U} (You may pay an additional {3}{U} as you cast this spell.)
// If this creature was kicked, it enters with two +1/+1 counters on it and with flying.
pub fn card() -> CardDefinition {
    let card =
        CardDefinition::creature(FAERIE_SQUADRON, "Faerie Squadron", "{U}", &["Faerie"], 1, 1)
            .with_ability(Ability::kicker("{3}{U}"));
    enters_kicked_with(
        card,
        Condition::Kicked,
        Amount::Fixed(2),
        Ability::Keyword(Keyword::Flying),
    )
}
