use crate::ids::TIME_REAPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Time Reaper: Flying, haste
// Consume Anomaly — Whenever this creature deals combat damage to a player, put target face-up card they own in exile on the bottom of their library. If you do, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIME_REAPER, "Time Reaper", "{3}{B}{B}", &["Alien", "Horror"], 4, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_exile()
                        .face_down(false)
                        .owned_by(ControllerFilter::TriggeringPlayer),
                )],
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Bottom,
                    }
                    .named("put"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("put"),
                            n: 1,
                        },
                        Effect::gain_life(3),
                    ),
                ]),
            )
            .with_text("Consume Anomaly — Whenever this creature deals combat damage to a player, put target face-up card they own in exile on the bottom of their library. If you do, you gain 3 life."),
        )
}
