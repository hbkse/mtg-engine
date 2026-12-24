use crate::helpers::*;
use crate::ids::ULTIMA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ultima: Destroy all artifacts and creatures. End the turn. (Exile all spells and abilities from the stack, including this card. The player whose turn it is discards down to their maximum hand size. Damage wears off, and "this turn" and "until end of turn" effects end.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ULTIMA, "Ultima", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(artifact_or_creature())),
            Effect::EndTheTurn,
        ]),
    )
}
