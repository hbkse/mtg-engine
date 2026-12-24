use crate::helpers::*;
use crate::ids::TROVE_WARDEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Trove Warden: Vigilance
// Landfall — Whenever a land you control enters, exile target permanent card with mana value 3 or less from your graveyard.
// When this creature dies, put each permanent card exiled with it onto the battlefield under the control of that card's owner.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TROVE_WARDEN, "Trove Warden", "{2}{W}{W}", &["Cat", "Beast"], 3, 4)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::object(
                    permanent_card(FilterZone::Graveyard)
                        .you_control()
                        .max_mana_value(3),
                )],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("Landfall — Whenever a land you control enters, exile target permanent card with mana value 3 or less from your graveyard."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(permanent_card(FilterZone::Exile).exiled_with_source()),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("When this creature dies, put each permanent card exiled with it onto the battlefield under the control of that card's owner."),
        )
}
