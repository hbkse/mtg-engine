use crate::helpers::*;
use crate::ids::ROAR_OF_CHALLENGE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Roar of Challenge: All creatures able to block target creature this turn do so.
// Ferocious — That creature gains indestructible until end of turn if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROAR_OF_CHALLENGE, "Roar of Challenge", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 509.1c: a requirement for every creature able to block it.
            Effect::restrict(Objects::Target(0), Restriction::AllAbleToBlockDoSo),
            Effect::when(
                ferocious(),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ),
        ]),
    )
}
