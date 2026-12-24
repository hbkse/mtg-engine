use crate::ids::MASK_OF_THE_SCHEMER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mask of the Schemer: Whenever equipped creature deals combat damage to a player, it connives X, where X is the amount of damage it dealt to that player. (Draw X cards, then discard X cards. Put a +1/+1 counter on that creature for each nonland card discarded this way.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MASK_OF_THE_SCHEMER, "Mask of the Schemer", "{2}{U}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::connive_objects_n(Objects::Triggering, Amount::EventAmount),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, it connives X, where X is the amount of damage it dealt to that player."),
        )
}
