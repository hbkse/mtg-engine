use crate::helpers::*;
use crate::ids::DIG_SITE_INVENTORY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dig Site Inventory: Put a +1/+1 counter on target creature you control. It gains vigilance until end of turn.
// Flashback {W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIG_SITE_INVENTORY, "Dig Site Inventory", "{W}")
        .with_ability(Ability::flashback("{W}"))
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Vigilance),
            ]),
        )
}
