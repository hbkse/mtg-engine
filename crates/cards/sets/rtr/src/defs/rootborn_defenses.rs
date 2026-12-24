use crate::helpers::*;
use crate::ids::ROOTBORN_DEFENSES;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rootborn Defenses: Populate. Creatures you control gain indestructible until end of turn. (To populate, create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROOTBORN_DEFENSES, "Rootborn Defenses", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::populate(),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Indestructible,
            ),
        ]),
    )
}
