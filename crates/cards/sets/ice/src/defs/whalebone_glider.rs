use crate::helpers::*;
use crate::ids::WHALEBONE_GLIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Whalebone Glider: {2}, {T}: Target creature with power 3 or less gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WHALEBONE_GLIDER, "Whalebone Glider", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text(
            "{2}, {T}: Target creature with power 3 or less gains flying until end of turn.",
        ),
    )
}
