use crate::helpers::*;
use crate::ids::BOGSLITHERS_EMBRACE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bogslither's Embrace: As an additional cost to cast this spell, blight 1 or pay {3}. (To blight 1, put a -1/-1 counter on a creature you control.)
// Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOGSLITHERS_EMBRACE, "Bogslither's Embrace", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::BlightOrPay {
            count: 1,
            mana: cost("{3}"),
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
}
