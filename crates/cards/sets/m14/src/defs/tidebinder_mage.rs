use crate::ids::TIDEBINDER_MAGE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tidebinder Mage: When this creature enters, tap target red or green creature an opponent controls. That creature doesn't untap during its controller's untap step for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDEBINDER_MAGE,
        "Tidebinder Mage",
        "{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::Red)
                    .color(Color::Green)
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                // Rule 611.2b: the effect lasts while you control this.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::DoesntUntap,
                    )),
                },
            ]),
        )
        .with_text("When this creature enters, tap target red or green creature an opponent controls. That creature doesn't untap during its controller's untap step for as long as you control this creature."),
    )
}
