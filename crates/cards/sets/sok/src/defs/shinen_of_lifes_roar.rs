use crate::helpers::*;
use crate::ids::SHINEN_OF_LIFES_ROAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Shinen of Life's Roar: All creatures able to block this creature do so.
// Channel — {2}{G}{G}, Discard this card: All creatures able to block target creature this turn do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHINEN_OF_LIFES_ROAR, "Shinen of Life's Roar", "{1}{G}", &["Spirit"], 1, 2)
.with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AllAbleToBlockDoSo,
    }))
.with_ability(channel("{2}{G}{G}", vec![TargetSpec::creature()], Effect::restrict(Objects::Target(0), Restriction::AllAbleToBlockDoSo), "Channel — {2}{G}{G}, Discard this card: All creatures able to block target creature this turn do so."))
}
