use crate::ids::COALSTOKE_GEARHULK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Coalstoke Gearhulk: Menace, deathtouch
// When this creature enters, put target creature card with mana value 4 or less from a graveyard onto the battlefield under your control with a finality counter on it. That creature gains menace, deathtouch, and haste. At the beginning of your next end step, exile that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COALSTOKE_GEARHULK,
        "Coalstoke Gearhulk",
        "{1}{B}{B}{R}{R}",
        &["Construct"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Menace, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Graveyard)
                    .with_type(CardType::Creature)
                    .max_mana_value(4),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                }.named("entered"),
                // Rule 611.2a: no duration stated, so it lasts.
                Effect::Continuous {
                    what: Objects::named("entered"),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Menace),
                            Ability::Keyword(Keyword::Deathtouch),
                            Ability::Keyword(Keyword::Haste),
                        ],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::End, Who::You))),
                    Effect::exile(Objects::Target(0)),
                ),
            ]),
        )
        .with_text("When this creature enters, put target creature card with mana value 4 or less from a graveyard onto the battlefield under your control with a finality counter on it. That creature gains menace, deathtouch, and haste. At the beginning of your next end step, exile that creature."),
    )
}
