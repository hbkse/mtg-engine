use crate::helpers::*;
use crate::ids::VAT_OF_REBIRTH;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Vat of Rebirth: Whenever another artifact or creature you control is put into a graveyard from the battlefield, put an oil counter on this artifact.
// {2}{B}, {T}, Remove four oil counters from this artifact: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VAT_OF_REBIRTH, "Vat of Rebirth", "{B}")
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    artifact_or_creature().you_control().other(),
                    FilterZone::Battlefield,
                ),
                vec![],
                put_counters(Objects::This, oil(), 1),
            )
            .with_text("Whenever another artifact or creature you control is put into a graveyard from the battlefield, put an oil counter on this artifact."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{2}{B}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: oil(),
                        count: 4,
                    },
                ],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("{2}{B}, {T}, Remove four oil counters from this artifact: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery."),
        )
}
