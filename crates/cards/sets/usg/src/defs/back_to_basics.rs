use crate::ids::BACK_TO_BASICS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Back to Basics: Nonbasic lands don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BACK_TO_BASICS, "Back to Basics", "{2}{U}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
            restriction: Restriction::DoesntUntap,
        }),
    )
}
