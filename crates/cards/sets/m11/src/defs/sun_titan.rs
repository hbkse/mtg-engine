use crate::helpers::*;
use crate::ids::SUN_TITAN;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Sun Titan: Vigilance
// Whenever this creature enters or attacks, you may return target permanent card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUN_TITAN, "Sun Titan", "{4}{W}{W}", &["Giant"], 6, 6)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(
                    permanent_card(FilterZone::Graveyard)
                        .you_control()
                        .max_mana_value(3),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                },
            )
            .with_text("Whenever this creature enters or attacks, you may return target permanent card with mana value 3 or less from your graveyard to the battlefield."),
        )
}
