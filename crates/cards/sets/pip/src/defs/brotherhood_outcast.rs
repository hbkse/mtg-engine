use crate::helpers::*;
use crate::ids::BROTHERHOOD_OUTCAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brotherhood Outcast: When this creature enters, choose one —
// • Return target Aura or Equipment card with mana value 3 or less from your graveyard to the battlefield.
// • Put a shield counter on target creature. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROTHERHOOD_OUTCAST, "Brotherhood Outcast", "{2}{W}", &["Human", "Soldier"], 3, 2)
        .with_ability(
            Ability::triggered_modal(
                Trigger::this_enters(),
                None,
                vec![
                    (
                        vec![TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .subtype("Aura")
                                .subtype("Equipment")
                                .max_mana_value(3),
                        )],
                        // Rules 303.4f-g: an Aura's controller-to-be chooses what
                        // it enchants; with nothing it can enchant, it stays.
                        Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ),
                    (
                        vec![TargetSpec::creature()],
                        put_counters(Objects::Target(0), CounterKind::shield(), 1),
                    ),
                ],
                false,
            )
            .with_text("When this creature enters, choose one —\n• Return target Aura or Equipment card with mana value 3 or less from your graveyard to the battlefield.\n• Put a shield counter on target creature."),
        )
}
