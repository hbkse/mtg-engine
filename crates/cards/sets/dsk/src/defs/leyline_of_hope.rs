use crate::helpers::*;
use crate::ids::LEYLINE_OF_HOPE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};

// Leyline of Hope: If this card is in your opening hand, you may begin the game with it on the battlefield.
// If you would gain life, you gain that much life plus 1 instead.
// As long as you have at least 7 life more than your starting life total, creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_HOPE, "Leyline of Hope", "{2}{W}{W}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        // Rule 614.1a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Plus(Amount::Fixed(1)),
        }))
        .with_ability(self_static(
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    Box::new(Amount::StartingLife),
                ),
                n: 7,
            },
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
}
