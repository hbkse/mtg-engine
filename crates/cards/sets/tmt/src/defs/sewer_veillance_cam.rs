use crate::helpers::*;
use crate::ids::SEWER_VEILLANCE_CAM;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sewer-veillance Cam: Flash
// When this artifact enters or leaves the battlefield, you may tap or untap target creature.
// {3}{U}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SEWER_VEILLANCE_CAM, "Sewer-veillance Cam", "{U}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::Untap(Objects::Target(0)),
                    ])),
                },
            )
            .with_text("When this artifact enters or leaves the battlefield, you may tap or untap target creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
            )
            .with_text("{3}{U}, Sacrifice this artifact: Draw two cards."),
        )
}
