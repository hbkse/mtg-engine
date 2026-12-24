use crate::helpers::*;
use crate::ids::NOVA_PENTACLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nova Pentacle: {3}, {T}: The next time a source of your choice would deal damage to you this turn, that damage is dealt to target creature of an opponent's choice instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NOVA_PENTACLE, "Nova Pentacle", "{4}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature().of_an_opponents_choice()],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next_time()
                .redirect_to(DamageTo::Target(0))
                .from_chosen_source(ObjectFilter::permanent()),
        )
        .with_text("{3}, {T}: The next time a source of your choice would deal damage to you this turn, that damage is dealt to target creature of an opponent's choice instead."),
    )
}
