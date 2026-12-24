use crate::helpers::*;
use crate::ids::GEORGIOU_TERRAN_EMPEROR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Georgiou, Terran Emperor: You don't lose the game for having 0 or less life.
// At the beginning of your end step, you lose 3 life and draw a card. Then if your life total is 0 or less, create ten 1/1 red Officer creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEORGIOU_TERRAN_EMPEROR,
        "Georgiou, Terran Emperor",
        "{4}{B}{B}",
        &["Human", "Rogue", "Noble"],
        4,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::NoLossForZeroLife))
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                lose(3, PlayerRef::Controller),
                Effect::draw(1),
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::LifeOf(PlayerRef::Controller),
                        n: 1,
                    })),
                    Effect::create_tokens(token("trk", token_ids::OFFICER), 10),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, you lose 3 life and draw a card. Then if your life total is 0 or less, create ten 1/1 red Officer creature tokens."),
    )
}
