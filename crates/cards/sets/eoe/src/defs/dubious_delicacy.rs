use crate::helpers::*;
use crate::ids::DUBIOUS_DELICACY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dubious Delicacy: Flash
// When this artifact enters, up to one target creature gets -3/-3 until end of turn.
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
// {2}, {T}, Sacrifice this artifact: Target opponent loses 3 life.
pub fn card() -> CardDefinition {
    let sacrifice = || vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis];
    CardDefinition::artifact(DUBIOUS_DELICACY, "Dubious Delicacy", "{2}{B}")
        .with_subtypes(&["Food"])
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().optional()],
                Effect::pump(0, -3, -3),
            )
            .with_text(
                "When this artifact enters, up to one target creature gets -3/-3 until end of turn.",
            ),
        )
        .with_ability(
            Ability::activated(sacrifice(), vec![], Effect::gain_life(3))
                .with_text("{2}, {T}, Sacrifice this artifact: You gain 3 life."),
        )
        .with_ability(
            Ability::activated(
                sacrifice(),
                vec![TargetSpec::opponent()],
                lose(3, PlayerRef::Target(0)),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Target opponent loses 3 life."),
        )
}
