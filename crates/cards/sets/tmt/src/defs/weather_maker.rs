use crate::helpers::*;
use crate::ids::WEATHER_MAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::TargetSpec;

// Weather Maker: Landfall — Whenever a land you control enters, put a charge counter on this artifact.
// {T}: Add one mana of any color.
// {T}, Remove two charge counters from this artifact: Add {C}{C}.
// {T}, Remove three charge counters from this artifact: It deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WEATHER_MAKER, "Weather Maker", "{3}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Landfall — Whenever a land you control enters, put a charge counter on this artifact."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: named("charge"),
                    count: 2,
                },
            ],
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
        ))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 3,
                    },
                ],
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("{T}, Remove three charge counters from this artifact: It deals 3 damage to any target."),
        )
}
