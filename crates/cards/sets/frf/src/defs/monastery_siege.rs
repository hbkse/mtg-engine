use crate::helpers::*;
use crate::ids::MONASTERY_SIEGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Monastery Siege: As this enchantment enters, choose Khans or Dragons.
// • Khans — At the beginning of your draw step, draw an additional card, then discard a card.
// • Dragons — Spells your opponents cast that target you or a permanent you control cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MONASTERY_SIEGE, "Monastery Siege", "{2}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::step_begins(Step::Draw, Who::You),
                        vec![],
                        Effect::seq(vec![Effect::draw(1), discard(1)]),
                    )
                    .with_text("At the beginning of your draw step, draw an additional card, then discard a card."),
                ),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::CostIncrease {
                spells: ObjectFilter::spell()
                    .controlled_by(ControllerFilter::Opponent)
                    .any_of(vec![
                        ObjectFilter::spell().targeting(ObjectFilter::permanent().you_control()),
                        ObjectFilter::spell().targeting_player(ControllerFilter::You),
                    ]),
                amount: 2,
            },
        ))
}
