use crate::ids::THRAKKUS_THE_BUTCHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thrakkus the Butcher: Trample
// Whenever Thrakkus attacks, double the power of each Dragon you control until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THRAKKUS_THE_BUTCHER, "Thrakkus the Butcher", "{3}{R}{G}", &["Dragon", "Peasant"], 3, 4)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_attacks(Effect::double_power(Objects::Matching(
                ObjectFilter::permanent().subtype("Dragon").you_control(),
            )))
            .with_text("Whenever Thrakkus attacks, double the power of each Dragon you control until end of turn."),
        )
}
