use crate::helpers::*;
use crate::ids::ARNJLOTS_ASCENT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arnjlot's Ascent: Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// {1}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARNJLOTS_ASCENT, "Arnjlot's Ascent", "{1}{U}{U}")
        .with_ability(Ability::cumulative_upkeep("{U}"))
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text("{1}: Target creature gains flying until end of turn."),
        )
}
