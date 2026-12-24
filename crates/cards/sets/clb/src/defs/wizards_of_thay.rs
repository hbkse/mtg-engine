use crate::ids::WIZARDS_OF_THAY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wizards of Thay: Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// Instant and sorcery spells you cast cost {1} less to cast.
// You may cast sorcery spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIZARDS_OF_THAY,
        "Wizards of Thay",
        "{3}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(Ability::myriad())
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Sorcery),
    }))
}
