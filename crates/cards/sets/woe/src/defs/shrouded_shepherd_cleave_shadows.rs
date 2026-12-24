use crate::helpers::*;
use crate::ids::SHROUDED_SHEPHERD_CLEAVE_SHADOWS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shrouded Shepherd: When this creature enters, target creature you control gets +2/+2 until end of turn.
// // Cleave Shadows: Creatures your opponents control get -1/-1 until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHROUDED_SHEPHERD_CLEAVE_SHADOWS,
        "Shrouded Shepherd",
        "{1}{W}",
        &["Spirit", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::pump(0, 2, 2),
        )
        .with_text(
            "When this creature enters, target creature you control gets +2/+2 until end of turn.",
        ),
    )
    .with_adventure(
        CardDefinition::sorcery(SHROUDED_SHEPHERD_CLEAVE_SHADOWS, "Cleave Shadows", "{1}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::Pump {
                    what: Objects::Matching(opponents_creatures()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            ),
    )
}
