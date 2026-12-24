use crate::ids::NIGHTHAZE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nighthaze: Target creature gains swampwalk until end of turn. (It can't be blocked as long as defending player controls a Swamp.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NIGHTHAZE, "Nighthaze", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Swampwalk),
            Effect::draw(1),
        ]),
    )
}
