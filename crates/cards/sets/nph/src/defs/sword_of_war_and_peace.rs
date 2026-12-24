use crate::helpers::*;
use crate::ids::SWORD_OF_WAR_AND_PEACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Sword of War and Peace: Equipped creature gets +2/+2 and has protection from red and from white.
// Whenever equipped creature deals combat damage to a player, this Equipment deals damage to that player equal to the number of cards in their hand and you gain 1 life for each card in your hand.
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
        SWORD_OF_WAR_AND_PEACE,
        "Sword of War and Peace",
        "{3}",
        "{2}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(protection(Color::Red))
    .with_ability(protection(Color::White))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                    ),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(ObjectFilter::card_in_hand().you_own()),
                },
            ]),
        )
        .with_text("Whenever equipped creature deals combat damage to a player, this Equipment deals damage to that player equal to the number of cards in their hand and you gain 1 life for each card in your hand."),
    )
}
