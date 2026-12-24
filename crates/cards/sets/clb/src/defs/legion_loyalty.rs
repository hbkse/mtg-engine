use crate::helpers::*;
use crate::ids::LEGION_LOYALTY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Legion Loyalty: Creatures you control have myriad. (Whenever a creature with myriad attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEGION_LOYALTY, "Legion Loyalty", "{6}{W}{W}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::myriad()),
        }),
    )
}
