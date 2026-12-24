use crate::helpers::*;
use crate::ids::PEGASUS_STAMPEDE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pegasus Stampede: Buyback—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast this spell. If you do, put this card into your hand as it resolves.)
// Create a 1/1 white Pegasus creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PEGASUS_STAMPEDE, "Pegasus Stampede", "{1}{W}")
        .with_ability(Ability::buyback_with(vec![Cost::sacrifice_permanents(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            1,
            vec![],
        )]))
        .spell(
            vec![],
            Effect::create_tokens(token("cma", token_ids::PEGASUS_1_1_WHITE), 1),
        )
}
