use crate::helpers::*;
use crate::ids::BUBBLING_BEEBLES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Bubbling Beebles: This creature can't be blocked as long as defending player controls an enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUBBLING_BEEBLES,
        "Bubbling Beebles",
        "{4}{U}",
        &["Beeble"],
        3,
        3,
    )
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .controlled_by(ControllerFilter::DefendingPlayer),
        ),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
