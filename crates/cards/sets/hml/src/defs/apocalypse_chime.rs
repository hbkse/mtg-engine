use crate::helpers::*;
use crate::ids::APOCALYPSE_CHIME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Apocalypse Chime: {2}, {T}, Sacrifice this artifact: Destroy all nontoken permanents with a name originally printed in the Homelands expansion. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(APOCALYPSE_CHIME, "Apocalypse Chime", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::destroy_no_regeneration(Objects::Matching(expansions::originally_printed_in(
                ObjectFilter::permanent().token(false),
                expansions::HOMELANDS,
            ))),
        )
        .with_text("{2}, {T}, Sacrifice this artifact: Destroy all nontoken permanents with a name originally printed in the Homelands expansion. They can't be regenerated."),
    )
}
