use crate::helpers::*;
use crate::ids::THUNDERING_MIGHTMARE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Thundering Mightmare: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as Thundering Mightmare is paired with another creature, each of those creatures has "Whenever an opponent casts a spell, put a +1/+1 counter on this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERING_MIGHTMARE,
        "Thundering Mightmare",
        "{4}{G}",
        &["Horse", "Spirit"],
        3,
        3,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever an opponent casts a spell, put a +1/+1 counter on this creature."),
    ))
}
