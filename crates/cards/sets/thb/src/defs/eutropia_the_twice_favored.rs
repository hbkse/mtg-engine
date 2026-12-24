use crate::helpers::*;
use crate::ids::EUTROPIA_THE_TWICE_FAVORED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Eutropia the Twice-Favored: Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on target creature. That creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EUTROPIA_THE_TWICE_FAVORED,
        "Eutropia the Twice-Favored",
        "{1}{G}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            constellation(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ]),
        )
        .with_text("Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on target creature. That creature gains flying until end of turn."),
    )
}
