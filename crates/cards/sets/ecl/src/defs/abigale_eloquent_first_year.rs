use crate::helpers::*;
use crate::ids::ABIGALE_ELOQUENT_FIRST_YEAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abigale, Eloquent First-Year: Flying, first strike, lifelink
// When Abigale enters, up to one other target creature loses all abilities. Put a flying counter, a first strike counter, and a lifelink counter on that creature.
pub fn card() -> CardDefinition {
    let counter = |kind: &str| put_counters(Objects::Target(0), named(kind), 1);
    CardDefinition::creature(
        ABIGALE_ELOQUENT_FIRST_YEAR,
        "Abigale, Eloquent First-Year",
        "{W/B}{W/B}",
        &["Bird", "Bard"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            Effect::seq(vec![
                // Rule 613.1f: it loses all abilities (no duration); the
                // keyword counters (122.1b) grant theirs afterwards.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_abilities: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                counter("flying"),
                counter("first strike"),
                counter("lifelink"),
            ]),
        )
        .with_text("When Abigale enters, up to one other target creature loses all abilities. Put a flying counter, a first strike counter, and a lifelink counter on that creature."),
    )
}
