use crate::helpers::*;
use crate::ids::SWORD_OF_BODY_AND_MIND;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Sword of Body and Mind: Equipped creature gets +2/+2 and has protection from green and from blue.
// Whenever equipped creature deals combat damage to a player, you create a 2/2 green Wolf creature token and that player mills ten cards.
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
        SWORD_OF_BODY_AND_MIND,
        "Sword of Body and Mind",
        "{3}",
        "{2}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(protection(Color::Green))
    .with_ability(protection(Color::Blue))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("som", token_ids::WOLF_2_2_GREEN), 1),
                Effect::Mill {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(10),
                },
            ]),
        )
        .with_text("Whenever equipped creature deals combat damage to a player, you create a 2/2 green Wolf creature token and that player mills ten cards."),
    )
}
