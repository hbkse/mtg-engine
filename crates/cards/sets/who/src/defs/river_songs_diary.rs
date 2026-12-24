use crate::helpers::instant_or_sorcery_spell;
use crate::ids::RIVER_SONGS_DIARY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// River Song's Diary: Imprint — Whenever a player casts an instant or sorcery spell from their hand, exile it instead of putting it into a graveyard as it resolves.
// At the beginning of your upkeep, if there are four or more cards exiled with this artifact, choose one of them at random. You may cast it without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RIVER_SONGS_DIARY, "River Song's Diary", "{3}")
        .with_subtypes(&["Book"])
        .with_ability(
            // Rules 608.2n / 614.1a / 607.2a.
            Ability::triggered(
                Trigger::casts(Who::Any, instant_or_sorcery_spell().cast_from_hand()),
                vec![],
                Effect::ExileAsItResolves {
                    spells: Objects::Triggering,
                    counters: vec![],
                    plotted: false,
                    optional: false,
                    if_you_do: Some(Box::new(Effect::exiled_with(
                        Objects::named("exiled"),
                        Objects::This,
                    ))),
                },
            )
            .with_text("Imprint — Whenever a player casts an instant or sorcery spell from their hand, exile it instead of putting it into a graveyard as it resolves."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::ExiledWithThis,
                        what: Aggregate::Count,
                    },
                    n: 4,
                },
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::ExiledWithThis,
                        filter: ObjectFilter::card_in_exile(),
                        count: 1,
                    }
                    .named("chosen"),
                    Effect::may_cast(Objects::named("chosen"), true),
                ]),
            )
            .with_text("At the beginning of your upkeep, if there are four or more cards exiled with this artifact, choose one of them at random. You may cast it without paying its mana cost."),
        )
}
