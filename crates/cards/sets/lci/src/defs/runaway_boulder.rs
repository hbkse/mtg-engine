use crate::ids::RUNAWAY_BOULDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Runaway Boulder: Flash
// When this artifact enters, it deals 6 damage to target creature an opponent controls.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RUNAWAY_BOULDER, "Runaway Boulder", "{6}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                Effect::damage(6, 0),
            )
            .with_text("When this artifact enters, it deals 6 damage to target creature an opponent controls."),
        )
        .with_ability(Ability::cycling("{2}"))
}
