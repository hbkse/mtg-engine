use crate::helpers::*;
use crate::ids::TSABOS_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tsabo's Assassin: {T}: Destroy target creature if it shares a color with the most common color among all permanents or a color tied for most common. A creature destroyed this way can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TSABOS_ASSASSIN, "Tsabo's Assassin", "{2}{B}{B}", &["Phyrexian", "Zombie", "Assassin"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::when(
                    shares_most_common_color(Objects::Target(0)),
                    Effect::destroy_no_regeneration(Objects::Target(0)),
                ),
            )
            .with_text("{T}: Destroy target creature if it shares a color with the most common color among all permanents or a color tied for most common. A creature destroyed this way can't be regenerated."),
        )
}
