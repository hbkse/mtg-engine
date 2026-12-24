use crate::helpers::*;
use crate::ids::FORCEFIELD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Forcefield: {1}: The next time an unblocked creature of your choice would deal combat damage to you this turn, prevent all but 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FORCEFIELD, "Forcefield", "{3}").with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next_time()
                .combat()
                .all_but(1)
                .from_chosen_source(ObjectFilter::creature().attacking().unblocked()),
        )
        .with_text("{1}: The next time an unblocked creature of your choice would deal combat damage to you this turn, prevent all but 1 of that damage."),
    )
}
