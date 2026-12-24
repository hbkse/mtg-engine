use crate::helpers::*;
use crate::ids::PUPPETEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Puppeteer: {U}, {T}: You may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PUPPETEER, "Puppeteer", "{2}{U}", &["Human", "Wizard"], 1, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::Untap(Objects::Target(0)),
                    ])),
                },
            )
            .with_text("{U}, {T}: You may tap or untap target creature."),
        )
}
