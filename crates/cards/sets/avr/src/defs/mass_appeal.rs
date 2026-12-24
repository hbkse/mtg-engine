use crate::helpers::*;
use crate::ids::MASS_APPEAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mass Appeal: Draw a card for each Human you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASS_APPEAL, "Mass Appeal", "{2}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(ObjectFilter::permanent().you_control().subtype("Human")),
        },
    )
}
