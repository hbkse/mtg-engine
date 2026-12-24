use crate::helpers::*;
use crate::ids::IYMRITH_DESERT_DOOM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Iymrith, Desert Doom: Flying
// Iymrith has ward {4} as long as it's untapped.
// Whenever Iymrith deals combat damage to a player, draw a card. Then if you have fewer than three cards in hand, draw cards equal to the difference.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IYMRITH_DESERT_DOOM, "Iymrith, Desert Doom", "{3}{U}{U}", &["Dragon"], 5, 5)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self().tapped(false),
        ability: Box::new(Ability::ward("{4}", 0)),
    }))
    .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::Fixed(3)),
                        Box::new(count(ObjectFilter::card_in_hand().you_control())),
                    ),
                    n: 1,
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Minus(
                        Box::new(Amount::Fixed(3)),
                        Box::new(count(ObjectFilter::card_in_hand().you_control())),
                    ),
                },
            ),
        ]),
    )
    .with_text("Whenever Iymrith deals combat damage to a player, draw a card. Then if you have fewer than three cards in hand, draw cards equal to the difference."))
}
