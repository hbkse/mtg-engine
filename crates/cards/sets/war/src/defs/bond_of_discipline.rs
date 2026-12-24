use crate::helpers::*;
use crate::ids::BOND_OF_DISCIPLINE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Bond of Discipline: Tap all creatures your opponents control. Creatures you control gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOND_OF_DISCIPLINE, "Bond of Discipline", "{4}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Tap(Objects::Matching(opponents_creature())),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Lifelink,
            ),
        ]),
    )
}
