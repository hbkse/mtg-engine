use crate::ids::TEMPEST_DJINN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*, Supertype};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tempest Djinn: Flying. This creature gets +1/+0 for each basic Island you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPEST_DJINN,
        "Tempest Djinn",
        "{U}{U}{U}",
        &["Djinn"],
        0,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(Land)
                        .supertype(Supertype::Basic)
                        .subtype("Island")
                        .you_control(),
                ),
                what: Aggregate::Count,
            }),
            1,
        ),
        toughness: Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(Land)
                        .supertype(Supertype::Basic)
                        .subtype("Island")
                        .you_control(),
                ),
                what: Aggregate::Count,
            }),
            0,
        ),
    }))
}
