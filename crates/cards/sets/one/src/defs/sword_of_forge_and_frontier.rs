use crate::helpers::*;
use crate::ids::SWORD_OF_FORGE_AND_FRONTIER;
use mtg_engine_core::ability::{Ability, DamageRecipient, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayUntil};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sword of Forge and Frontier: Equipped creature gets +2/+2 and has protection from red and from green.
// Whenever equipped creature deals combat damage to a player, exile the top two cards of your library. You may play those cards this turn. You may play an additional land this turn.
// Equip {2}
pub fn card() -> CardDefinition {
    let protection = |c: Color| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(c),
            )),
        })
    };
    CardDefinition::equipment(
        SWORD_OF_FORGE_AND_FRONTIER,
        "Sword of Forge and Frontier",
        "{3}",
        "{2}",
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(protection(Color::Red))
    .with_ability(protection(Color::Green))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                may_play_top(2, None, PlayUntil::EndOfTurn),
                Effect::this_turn_only(StaticAbility::AdditionalLand),
            ]),
        )
        .with_text("Whenever equipped creature deals combat damage to a player, exile the top two cards of your library. You may play those cards this turn. You may play an additional land this turn."),
    )
}
