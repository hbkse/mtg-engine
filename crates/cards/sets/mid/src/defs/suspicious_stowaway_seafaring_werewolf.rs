use crate::helpers::*;
use crate::ids::SUSPICIOUS_STOWAWAY_SEAFARING_WEREWOLF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Suspicious Stowaway: This creature can't be blocked.
// Whenever this creature deals combat damage to a player, draw a card, then discard a card.
// Daybound
// // Seafaring Werewolf: This creature can't be blocked.
// Whenever this creature deals combat damage to a player, draw a card.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUSPICIOUS_STOWAWAY_SEAFARING_WEREWOLF, "Suspicious Stowaway", "{1}{U}", &["Human", "Rogue", "Werewolf"], 1, 1)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        loot(),
    )
    .with_text("Whenever this creature deals combat damage to a player, draw a card, then discard a card."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(SUSPICIOUS_STOWAWAY_SEAFARING_WEREWOLF, "Seafaring Werewolf", "", &["Werewolf"], 2, 1)
        .with_color_indicator(&[Color::Green])
        .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
        .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::draw(1),
    )
    .with_text("Whenever this creature deals combat damage to a player, draw a card."))
        .with_ability(Ability::nightbound()),
    )
}
