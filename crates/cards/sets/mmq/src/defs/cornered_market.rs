use crate::ids::CORNERED_MARKET;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Cornered Market: Players can't cast spells with the same name as a nontoken permanent.
// Players can't play nonbasic lands with the same name as a nontoken permanent.
pub fn card() -> CardDefinition {
    let named_like_a_permanent = |filter: ObjectFilter| {
        filter.shares(SharedQuality::Name, ObjectFilter::permanent().token(false))
    };
    CardDefinition::enchantment(CORNERED_MARKET, "Cornered Market", "{2}{W}")
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: named_like_a_permanent(ObjectFilter::spell()),
            casters: Who::Any,
        }))
        .with_ability(Ability::Static(StaticAbility::cant_play_lands_matching(
            Who::Any,
            named_like_a_permanent(
                ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            ),
        )))
}
