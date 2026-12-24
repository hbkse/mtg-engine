use crate::ids::DUNGEON_GEISTS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dungeon Geists: Flying
// When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's untap step for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUNGEON_GEISTS,
        "Dungeon Geists",
        "{2}{U}{U}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                // Rule 611.2b: the effect lasts while you control this creature.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::DoesntUntap,
                    )),
                },
            ]),
        )
        .with_text("When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's untap step for as long as you control this creature."),
    )
}
