use crate::ids::KAYAS_ONSLAUGHT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kaya's Onslaught: Target creature gets +1/+1 and gains double strike until end of turn.
// Foretell {W}
pub fn card() -> CardDefinition {
    CardDefinition::instant(KAYAS_ONSLAUGHT, "Kaya's Onslaught", "{2}{W}")
        .with_ability(Ability::foretell("{W}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), DoubleStrike),
            ]),
        )
}
