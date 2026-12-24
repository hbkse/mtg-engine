use crate::helpers::*;
use crate::ids::THE_BATTLE_OF_BYWATER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// The Battle of Bywater: Destroy all creatures with power 3 or greater. Then create a Food token for each creature you control. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THE_BATTLE_OF_BYWATER, "The Battle of Bywater", "{1}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().min_power(3))),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ltr", token_ids::FOOD),
                count(creatures_you_control()),
            ),
        ]),
    )
}
