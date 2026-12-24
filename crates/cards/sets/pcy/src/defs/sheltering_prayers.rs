use crate::helpers::*;
use crate::ids::SHELTERING_PRAYERS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Sheltering Prayers: Basic lands each player controls have shroud as long as that player controls three or fewer lands. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::enchantment(SHELTERING_PRAYERS, "Sheltering Prayers", "{W}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            // Three minus the lands its controller controls is at least 0.
            filter: lands().supertype(Supertype::Basic).amount_for_it_at_least(
                Amount::Minus(
                    Box::new(Amount::Fixed(3)),
                    Box::new(count(
                        lands().controlled_by(ControllerFilter::ItsController),
                    )),
                ),
                0,
            ),
            ability: Box::new(Ability::Keyword(Keyword::Shroud)),
        }),
    )
}
