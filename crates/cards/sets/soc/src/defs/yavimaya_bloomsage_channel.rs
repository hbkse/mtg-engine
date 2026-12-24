use crate::helpers::*;
use crate::ids::YAVIMAYA_BLOOMSAGE_CHANNEL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yavimaya Bloomsage: At the beginning of your end step, put a +1/+1 counter on target creature you control. Then if that creature has power 7 or greater, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Channel: Until end of turn, any time you could activate a mana ability, you may pay 1 life. If you do, add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAVIMAYA_BLOOMSAGE_CHANNEL,
        "Yavimaya Bloomsage",
        "{2}{G}",
        &["Dryad", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().min_power(7),
                    },
                    Effect::BecomePrepared(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, put a +1/+1 counter on target creature you control. Then if that creature has power 7 or greater, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(YAVIMAYA_BLOOMSAGE_CHANNEL, "Channel", "{G}{G}").spell(
            vec![],
            // Rules 113.1b / 605.1a: a mana ability the player has until end
            // of turn.
            Effect::grant_player_abilities(vec![mana_ability(
                vec![Cost::PayLife(1)],
                Effect::add_mana(ManaType::Colorless),
            )]),
        ),
    )
}
