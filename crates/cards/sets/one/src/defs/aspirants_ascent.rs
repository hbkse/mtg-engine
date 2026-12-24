use crate::ids::ASPIRANTS_ASCENT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aspirant's Ascent: Until end of turn, target creature gets +1/+3 and gains flying and toxic 1. (Players dealt combat damage by that creature also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASPIRANTS_ASCENT, "Aspirant's Ascent", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 3),
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::gain_ability(Objects::Target(0), Ability::toxic(1)),
        ]),
    )
}
