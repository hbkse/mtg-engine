use crate::ids::PUMPKIN_BOMBARDMENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pumpkin Bombardment: As an additional cost to cast this spell, discard a card or pay {2}.
// Pumpkin Bombardment deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PUMPKIN_BOMBARDMENT, "Pumpkin Bombardment", "{B/R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardOrPay {
            filter: ObjectFilter::card_in_hand(),
            mana: ManaCost::parse("{2}").unwrap(),
        }))
        .spell(vec![TargetSpec::creature()], Effect::damage(3, 0))
}
