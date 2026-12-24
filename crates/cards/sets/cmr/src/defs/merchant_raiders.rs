use crate::ids::MERCHANT_RAIDERS;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Merchant Raiders: Whenever this creature or another Pirate you control enters, tap up to one target creature. That creature doesn't untap during its controller's untap step for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCHANT_RAIDERS,
        "Merchant Raiders",
        "{3}{U}",
        &["Human", "Pirate"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::enters(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Pirate")
                        .other(),
                ),
            ]),
            vec![TargetSpec::creature().optional()],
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
        .with_text("Whenever this creature or another Pirate you control enters, tap up to one target creature. That creature doesn't untap during its controller's untap step for as long as you control this creature."),
    )
}
