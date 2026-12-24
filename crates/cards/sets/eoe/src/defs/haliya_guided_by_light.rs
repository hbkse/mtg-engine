use crate::helpers::*;
use crate::ids::HALIYA_GUIDED_BY_LIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Haliya, Guided by Light: Whenever Haliya or another creature or artifact you control enters, you gain 1 life.
// At the beginning of your end step, draw a card if you've gained 3 or more life this turn.
// Warp {W} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALIYA_GUIDED_BY_LIGHT,
        "Haliya, Guided by Light",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                artifact_or_creature(),
            ])),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever Haliya or another creature or artifact you control enters, you gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // Not an intervening "if" (603.4): checked as it resolves.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::life_gained_this_turn(),
                    n: 3,
                },
                Effect::draw(1),
            ),
        )
        .with_text("At the beginning of your end step, draw a card if you've gained 3 or more life this turn."),
    )
    .with_ability(Ability::warp("{W}"))
}
