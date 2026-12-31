use crate::helpers::*;
use crate::ids::NINJAS_BLADES;
use mtg_engine_core::ability::{Ability, DamageRecipient, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::ObjectFilter;

// Ninja's Blades: Job select
// Equipped creature gets +1/+1, is a Ninja in addition to its other types, and has "Whenever this creature deals combat damage to a player, draw a card, then discard a card. That player loses life equal to the discarded card's mana value."
// Mutsunokami — Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(NINJAS_BLADES, "Ninja's Blades", "{2}{B}", "{2}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Ninja"]),
            ..Default::default()
        }))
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
                    Effect::seq(vec![
                        draw_then_discard(1, 1).named("drawn"),
                        Effect::LoseLife {
                            player: PlayerRef::Triggering,
                            amount: Amount::Quantity {
                                of: Objects::named("drawn"),
                                what: Quantity::ManaValue,
                            },
                        },
                    ]),
                )
                .with_text("Whenever this creature deals combat damage to a player, draw a card, then discard a card. That player loses life equal to the discarded card's mana value."),
            ),
        }))
}
