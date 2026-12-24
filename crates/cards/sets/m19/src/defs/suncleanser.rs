use crate::ids::SUNCLEANSER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Suncleanser: When this creature enters, choose one —
// • Remove all counters from target creature. It can't have counters put on it for as long as this creature remains on the battlefield.
// • Target opponent loses all counters. That player can't get counters for as long as this creature remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNCLEANSER,
        "Suncleanser",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        Effect::RemoveAllCounters(Objects::Target(0)),
                        Effect::ForAsLongAs {
                            condition: ForAsLongAs::SourceRemainsOnBattlefield,
                            effect: Box::new(Effect::Continuous {
                                what: Objects::Target(0),
                                kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Static(
                                    StaticAbility::cant_have_counters(
                                        ObjectFilter::attached_self(),
                                        None,
                                    ),
                                ))),
                                until_end_of_turn: true,
                            }),
                        },
                    ]),
                ),
                (
                    vec![TargetSpec::opponent()],
                    Effect::seq(vec![
                        Effect::LoseAllCounters(PlayerRef::Target(0)),
                        Effect::ForAsLongAs {
                            condition: ForAsLongAs::SourceRemainsOnBattlefield,
                            effect: Box::new(Effect::player_gets(
                                PlayerRef::Target(0),
                                StaticAbility::cant_get_counters(Who::You, None),
                            )),
                        },
                    ]),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Remove all counters from target creature. It can't have counters put on it for as long as this creature remains on the battlefield.\n• Target opponent loses all counters. That player can't get counters for as long as this creature remains on the battlefield."),
    )
}
