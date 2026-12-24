use crate::ids::GLUTTONOUS_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Gluttonous Hellkite: When you cast this spell, each player sacrifices X creatures. This creature enters with two +1/+1 counters on it for each creature sacrificed this way.
// Flying, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLUTTONOUS_HELLKITE,
        "Gluttonous Hellkite",
        "{X}{X}{B}{R}{G}",
        &["Dragon"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature(),
                    count: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ValueOfX,
                    },
                }
                .named("sacrificed"),
                // Rules 614.1c, 400.7d: only the permanent this spell
                // becomes, so nothing once it has left the stack.
                Effect::EntersWithCounters {
                    what: Objects::Matching(
                        ObjectFilter::spell().with(Predicate::Is(Objects::Triggering)),
                    ),
                    filter: ObjectFilter::permanent(),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Scaled(Box::new(Amount::named("sacrificed")), 2),
                },
            ]),
        )
        .with_text("When you cast this spell, each player sacrifices X creatures. This creature enters with two +1/+1 counters on it for each creature sacrificed this way."),
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
}
