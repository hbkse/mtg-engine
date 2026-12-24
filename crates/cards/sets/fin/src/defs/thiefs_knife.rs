use crate::helpers::*;
use crate::ids::THIEFS_KNIFE;
use mtg_engine_core::ability::{Ability, DamageRecipient, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Thief's Knife: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +1/+1, has "Whenever this creature deals combat damage to a player, draw a card," and is a Rogue in addition to its other types.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THIEFS_KNIFE, "Thief's Knife", "{2}{U}", "{4}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::deals_damage(
                        ObjectFilter::attached_self(),
                        Some(true),
                        DamageRecipient::Player(Who::Any),
                    ),
                    vec![],
                    Effect::draw(1),
                )
                .with_text("Whenever this creature deals combat damage to a player, draw a card"),
            ),
        }))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Rogue"]),
            ..Default::default()
        }))
}
