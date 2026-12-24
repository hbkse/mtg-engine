use crate::helpers::*;
use crate::ids::SERRAS_EMISSARY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Serra's Emissary: Flying
// As this creature enters, choose a card type.
// You and creatures you control have protection from the chosen card type.
pub fn card() -> CardDefinition {
    let protection =
        || Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_card_type());
    CardDefinition::creature(
        SERRAS_EMISSARY,
        "Serra's Emissary",
        "{4}{W}{W}{W}",
        &["Angel"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CardType))
    .with_ability(Ability::Static(StaticAbility::you_have(protection())))
    .with_ability(have(creatures_you_control(), protection()))
}
