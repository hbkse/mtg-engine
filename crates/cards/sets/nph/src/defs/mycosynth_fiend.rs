use crate::ids::MYCOSYNTH_FIEND;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mycosynth Fiend: This creature gets +1/+1 for each poison counter your opponents have.
pub fn card() -> CardDefinition {
    let poison = || Amount::poison_counters(PlayerRef::EachOpponent);
    CardDefinition::creature(
        MYCOSYNTH_FIEND,
        "Mycosynth Fiend",
        "{2}{G}",
        &["Phyrexian", "Horror"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: poison(),
        toughness: poison(),
    }))
}
