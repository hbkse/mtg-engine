use crate::helpers::*;
use crate::ids::KIMOYO_BEADS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Kimoyo Beads: At the beginning of your end step, choose one that hasn't been chosen —
// • AV Bead — Draw a card.
// • Communication Bead — Create two 1/1 white Soldier creature tokens.
// • Prime Bead — You gain 3 life. Exile this artifact, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KIMOYO_BEADS, "Kimoyo Beads", "{4}").with_ability(
        // Rule 700.2: never a mode chosen for this object before; the
        // returned artifact is a new object (400.7), so it starts over.
        Ability::triggered_modal(
            Trigger::your_end_step(),
            None,
            vec![
                (vec![], Effect::draw(1)),
                (
                    vec![],
                    Effect::create_tokens(token("msc", token_ids::SOLDIER_1_1_WHITE), 2),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::gain_life(3),
                        Effect::exile(Objects::This).named("exiled"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ]),
                ),
            ],
            true,
        )
        .with_text("At the beginning of your end step, choose one that hasn't been chosen —\n• AV Bead — Draw a card.\n• Communication Bead — Create two 1/1 white Soldier creature tokens.\n• Prime Bead — You gain 3 life. Exile this artifact, then return it to the battlefield under its owner's control."),
    )
}
