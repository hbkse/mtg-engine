use crate::helpers::*;
use crate::ids::YURIKO_HOPE_FROM_THE_SHADOWS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yuriko, Hope from the Shadows: Flash When Yuriko enters, choose one — • Target creature gets -X/-0 until end of turn, where X is the number of cards in your graveyard. • Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YURIKO_HOPE_FROM_THE_SHADOWS,
        "Yuriko, Hope from the Shadows",
        "{U}",
        &["Human", "Ninja"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::Scaled(
                            Box::new(count(ObjectFilter::card_in_graveyard().you_control())),
                            -1,
                        ),
                        toughness: Amount::Fixed(0),
                    },
                ),
                (vec![], Effect::surveil(2)),
            ],
            false,
        )
        .with_text("When Yuriko enters, choose one —"),
    )
}
