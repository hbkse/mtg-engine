use crate::helpers::*;
use crate::ids::GLAMDRING;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Glamdring: Equipped creature has first strike and gets +1/+0 for each instant and sorcery card in your graveyard.
// Whenever equipped creature deals combat damage to a player, you may cast an instant or sorcery spell from your hand with mana value less than or equal to that damage without paying its mana cost.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GLAMDRING, "Glamdring", "{2}", "{3}")
        .legendary()
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::FirstStrike))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: count(instant_or_sorcery_in_your_graveyard()),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::cast_any_number(
                    Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    true,
                )
                .cast_up_to(1)
                .casting_spells(
                    instant_or_sorcery_spell().max_mana_value_amount(Amount::EventAmount),
                ),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, you may cast an instant or sorcery spell from your hand with mana value less than or equal to that damage without paying its mana cost."),
        )
}
