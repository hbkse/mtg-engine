use crate::helpers::*;
use crate::ids::DISCIPLE_OF_PERDITION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disciple of Perdition: When this creature dies, choose one. If you have exactly 13 life, you may choose both instead.
// • You draw a card and you lose 1 life.
// • Exile target opponent's graveyard. That player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DISCIPLE_OF_PERDITION, "Disciple of Perdition", "{1}{B}", &["Human", "Warlock"], 1, 3)
        .with_ability(Ability::triggered_modal_choose(
            Trigger::this_dies(),
            None,
            2,
            vec![
                (vec![], Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)])),
                (
                    vec![TargetSpec::opponent()],
                    Effect::seq(vec![
                        Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard().controlled_by_target(0))),
                        lose(1, PlayerRef::Target(0)),
                    ]),
                ),
            ],
        )
        // Rule 700.2d: one, or one or both at exactly 13 life.
        .choosing_at_least(1)
        .choosing_amount(Amount::IfElse {
            condition: Box::new(Condition::AmountEquals { amount: Amount::LifeOf(PlayerRef::Controller), n: 13 }),
            then: Box::new(Amount::Fixed(2)),
            otherwise: Box::new(Amount::Fixed(1)),
        })
        .with_text("When this creature dies, choose one. If you have exactly 13 life, you may choose both instead.\n• You draw a card and you lose 1 life.\n• Exile target opponent's graveyard. That player loses 1 life."))
}
