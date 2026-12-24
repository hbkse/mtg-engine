use crate::helpers::*;
use crate::ids::DRINKER_OF_SORROW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Drinker of Sorrow: This creature can't block.
// Whenever this creature deals combat damage, sacrifice a permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRINKER_OF_SORROW,
        "Drinker of Sorrow",
        "{2}{B}",
        &["Horror"],
        5,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Anything,
            ),
            vec![],
            sacrifices(PlayerRef::Controller, ObjectFilter::permanent(), 1),
        )
        .with_text("Whenever this creature deals combat damage, sacrifice a permanent."),
    )
}
