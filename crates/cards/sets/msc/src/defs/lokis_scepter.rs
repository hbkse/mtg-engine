use crate::helpers::*;
use crate::ids::LOKIS_SCEPTER;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Loki's Scepter: When Loki's Scepter enters, gain control of target creature until end of turn. Untap that creature. Until end of turn, it becomes a Villain in addition to its other types and gains haste.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LOKIS_SCEPTER, "Loki's Scepter", "{2}{R}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    // Rule 205.1b: "in addition to its other types".
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Villain".into()],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                    Effect::gain_keyword(Objects::Target(0), Haste),
                ]),
            )
            .with_text("When Loki's Scepter enters, gain control of target creature until end of turn. Untap that creature. Until end of turn, it becomes a Villain in addition to its other types and gains haste."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
