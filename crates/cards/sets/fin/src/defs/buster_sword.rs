use crate::ids::BUSTER_SWORD;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Buster Sword: Equipped creature gets +3/+2.
// Whenever equipped creature deals combat damage to a player, draw a card, then you may cast a spell from your hand with mana value less than or equal to that damage without paying its mana cost.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BUSTER_SWORD, "Buster Sword", "{3}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    // Rule 608.2g: cast while the ability resolves; lands
                    // can't be cast (305.9).
                    Effect::CastAnyNumber {
                        what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                        free: true,
                        play_lands: false,
                        // The spell's mana value, as cast (601.3, 716.3).
                        spells: Some(
                            ObjectFilter::spell().max_mana_value_amount(Amount::EventAmount),
                        ),
                        max_total_mana_value: None,
                        exiled_instead_of_graveyard: false,
                        max: Some(1),
                    },
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, draw a card, then you may cast a spell from your hand with mana value less than or equal to that damage without paying its mana cost."),
        )
}
