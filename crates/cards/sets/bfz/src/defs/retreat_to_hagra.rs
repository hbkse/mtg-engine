use crate::helpers::*;
use crate::ids::RETREAT_TO_HAGRA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Retreat to Hagra: Landfall — Whenever a land you control enters, choose one —
// • Target creature gets +1/+0 and gains deathtouch until end of turn.
// • Each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RETREAT_TO_HAGRA, "Retreat to Hagra", "{2}{B}").with_ability(
        Ability::triggered_modal(
            landfall(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        Effect::Pump {
                            what: Objects::Target(0),
                            power: Amount::Fixed(1),
                            toughness: Amount::Fixed(0),
                        },
                        Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                    ]),
                ),
                (vec![], drain(1)),
            ],
            false,
        )
        .with_text("Landfall — Whenever a land you control enters, choose one —\n• Target creature gets +1/+0 and gains deathtouch until end of turn.\n• Each opponent loses 1 life and you gain 1 life."),
    )
}
