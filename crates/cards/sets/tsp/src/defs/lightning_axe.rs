use crate::helpers::*;
use crate::ids::LIGHTNING_AXE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lightning Axe: As an additional cost to cast this spell, discard a card or pay {5}.
// Lightning Axe deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTNING_AXE, "Lightning Axe", "{R}")
        // Rules 118.8 / 701.9a.
        .with_ability(Ability::AdditionalCost(Cost::DiscardOrPay {
            filter: ObjectFilter::card_in_hand(),
            mana: cost("{5}"),
        }))
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
