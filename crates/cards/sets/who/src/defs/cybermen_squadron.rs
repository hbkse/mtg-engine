use crate::ids::CYBERMEN_SQUADRON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Cybermen Squadron: Nonlegendary artifact creatures you control have myriad. (Whenever a creature with myriad attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYBERMEN_SQUADRON,
        "Cybermen Squadron",
        "{7}",
        &["Cyberman"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .not_supertype(Supertype::Legendary)
            .you_control(),
        ability: Box::new(Ability::myriad()),
    }))
}
