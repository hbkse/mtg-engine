use crate::helpers::*;
use crate::ids::RIDERS_OF_GAVONY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Riders of Gavony: Vigilance
// As this creature enters, choose a creature type.
// Human creatures you control have protection from creatures of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIDERS_OF_GAVONY,
        "Riders of Gavony",
        "{2}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    // Rule 607.2d: the protection reads this creature's choice.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().subtype("Human"),
        ability: Box::new(Ability::ProtectionFrom(
            ObjectFilter::creature().chosen_type(),
        )),
    }))
}
