use crate::helpers::*;
use crate::ids::MOGIS_GOD_OF_SLAUGHTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Mogis, God of Slaughter: Indestructible
// As long as your devotion to black and red is less than seven, Mogis isn't a creature.
// At the beginning of each opponent's upkeep, Mogis deals 2 damage to that player unless they sacrifice a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOGIS_GOD_OF_SLAUGHTER,
        "Mogis, God of Slaughter",
        "{2}{B}{R}",
        &["God"],
        7,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Black, Color::Red], 7))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature().controlled_by(ControllerFilter::ThatPlayer),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ThatPlayer),
                        amount: Amount::Fixed(2),
                    })),
                }),
            },
        )
        .with_text("At the beginning of each opponent's upkeep, Mogis deals 2 damage to that player unless they sacrifice a creature of their choice."),
    )
}
