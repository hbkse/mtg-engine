use crate::ids::LAZOTEP_PLATING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lazotep Plating: Amass Zombies 1.
// You and permanents you control gain hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAZOTEP_PLATING, "Lazotep Plating", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::amass_you("Zombie", 1),
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::you_have(
                Ability::Keyword(Keyword::Hexproof),
            ))]),
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().you_control()),
                Keyword::Hexproof,
            ),
        ]),
    )
}
