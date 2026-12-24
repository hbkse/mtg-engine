use crate::ids::CEPHALID_INKSHROUDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Cephalid Inkshrouder: Discard a card: This creature gains shroud until end of turn and can't be blocked this turn. (A creature with shroud can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CEPHALID_INKSHROUDER, "Cephalid Inkshrouder", "{2}{U}", &["Octopus"], 2, 1)
    .with_ability(Ability::activated(vec![Cost::DiscardCard], vec![], Effect::seq(vec![Effect::gain_keyword(Objects::This, Keyword::Shroud), Effect::restrict(Objects::This, Restriction::CantBeBlocked)])).with_text("Discard a card: This creature gains shroud until end of turn and can't be blocked this turn."))
}
