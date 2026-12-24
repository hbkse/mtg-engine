use crate::ids::DEAD_RINGERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dead Ringers: Destroy two target nonblack creatures unless either one is a color the other isn't. They can't be regenerated.
pub fn card() -> CardDefinition {
    let is = |i: usize, filter: ObjectFilter| Condition::Matches {
        what: Objects::Target(i),
        filter,
    };
    // Rule 608.2b: with one of them an illegal target, its colors aren't
    // known, so neither is destroyed.
    let mut same_colors = vec![
        is(0, ObjectFilter::creature()),
        is(1, ObjectFilter::creature()),
    ];
    same_colors.extend(Color::ALL.iter().map(|c| {
        let colored = || ObjectFilter::creature().color(*c);
        let not = |i| Condition::Not(Box::new(is(i, colored())));
        Condition::Any(vec![
            Condition::All(vec![is(0, colored()), is(1, colored())]),
            Condition::All(vec![not(0), not(1)]),
        ])
    }));
    let nonblack = || TargetSpec::object(ObjectFilter::creature().not_color(Color::Black));
    CardDefinition::sorcery(DEAD_RINGERS, "Dead Ringers", "{4}{B}").spell(
        vec![nonblack(), nonblack()],
        Effect::when(
            Condition::All(same_colors),
            Effect::destroy_no_regeneration(Objects::EachTarget),
        ),
    )
}
