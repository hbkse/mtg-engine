use crate::helpers::*;
use crate::ids::GREAT_DIVIDE_GUIDE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Great Divide Guide: Each land and Ally you control has "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREAT_DIVIDE_GUIDE,
        "Great Divide Guide",
        "{1}{G}",
        &["Human", "Scout", "Ally"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().you_control().any_of(vec![
            ObjectFilter::permanent().with_type(CardType::Land),
            ObjectFilter::permanent().subtype("Ally"),
        ]),
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
}
