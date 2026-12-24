use crate::helpers::*;
use crate::ids::ANGELHEART_VIAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Angelheart Vial: Whenever you're dealt damage, you may put that many charge counters on this artifact.
// {2}, {T}, Remove four charge counters from this artifact: You gain 2 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ANGELHEART_VIAL, "Angelheart Vial", "{5}")
        .with_ability(
            Ability::triggered(
                Trigger::player_dealt_damage(Who::You, None),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::This,
                        counter: named("charge"),
                        count: Amount::EventAmount,
                    }),
                },
            )
            .with_text("Whenever you're dealt damage, you may put that many charge counters on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 4,
                    },
                ],
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::draw(1)]),
            )
            .with_text("{2}, {T}, Remove four charge counters from this artifact: You gain 2 life and draw a card."),
        )
}
