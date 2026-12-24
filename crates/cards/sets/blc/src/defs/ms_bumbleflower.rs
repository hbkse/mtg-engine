use crate::helpers::*;
use crate::ids::MS_BUMBLEFLOWER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ms. Bumbleflower: Vigilance
// Whenever you cast a spell, target opponent draws a card. Put a +1/+1 counter on target creature. It gains flying until end of turn. If this is the second time this ability has resolved this turn, you draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MS_BUMBLEFLOWER,
        "Ms. Bumbleflower",
        "{1}{G}{W}{U}",
        &["Rabbit", "Citizen"],
        1,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![TargetSpec::opponent(), TargetSpec::creature()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
                plus_one(Objects::Target(1), 1),
                Effect::gain_keyword(Objects::Target(1), Keyword::Flying),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    Effect::draw(2),
                ),
            ]),
        )
        .with_text("Whenever you cast a spell, target opponent draws a card. Put a +1/+1 counter on target creature. It gains flying until end of turn. If this is the second time this ability has resolved this turn, you draw two cards."),
    )
}
