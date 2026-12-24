use crate::ids::MUTATED_CULTIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Mutated Cultist: Devoid (This card has no color.)
// When you cast this spell, remove all counters from up to one target permanent or opponent. The next spell you cast this turn costs {1} less to cast for each counter removed this way.
// Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUTATED_CULTIST,
        "Mutated Cultist",
        "{2}{B}",
        &["Eldrazi", "Horror"],
        1,
        3,
    )
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::permanent()),
                TargetFilter::Player(ControllerFilter::Opponent),
            ]))
            .optional()],
            Effect::seq(vec![
                // Rule 122.1: whichever the target is, every kind.
                Effect::RemoveAllCounters(Objects::Target(0)).named("removed"),
                Effect::LoseAllCounters(PlayerRef::Target(0)).joining("removed"),
                // Rules 608.2h / 611.2f: the number is fixed now.
                Effect::NextSpellThisTurn {
                    spells: ObjectFilter::spell(),
                    ability: Box::new(Ability::CostsLessBy(Amount::named("removed"))),
                },
            ]),
        )
        .with_text("When you cast this spell, remove all counters from up to one target permanent or opponent. The next spell you cast this turn costs {1} less to cast for each counter removed this way."),
    )
    .with_keywords(&[Keyword::Deathtouch])
}
