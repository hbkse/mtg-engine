use crate::helpers::*;
use crate::ids::TEMPERED_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Tempered Sliver: Sliver creatures you control have "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it."
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEMPERED_SLIVER, "Tempered Sliver", "{2}{G}", &["Sliver"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control().subtype("Sliver"),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    plus_one_counter(Objects::This),
                )
                .with_text("Whenever this creature deals combat damage to a player, put a +1/+1 counter on it."),
            ),
        }))
}
