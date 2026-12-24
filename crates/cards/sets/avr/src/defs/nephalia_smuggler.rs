use crate::helpers::*;
use crate::ids::NEPHALIA_SMUGGLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nephalia Smuggler: {3}{U}, {T}: Exile another target creature you control, then return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEPHALIA_SMUGGLER, "Nephalia Smuggler", "{U}", &["Human", "Rogue"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}"), Cost::Tap],
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("{3}{U}, {T}: Exile another target creature you control, then return that card to the battlefield under your control."),
        )
}
