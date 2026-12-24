use crate::helpers::*;
use crate::ids::WORF_INTELLIGENCE_CONTRACTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Worf, Intelligence Contractor: When Worf enters, for each opponent, gain control of up to one target creature that player controls with mana value 3 or less until end of turn. Untap those creatures. Until end of turn, they become Warriors in addition to their other types and gain haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORF_INTELLIGENCE_CONTRACTOR,
        "Worf, Intelligence Contractor",
        "{2}{R}",
        &["Klingon", "Warrior", "Spy"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        // Two-player exactness: one opponent, so one optional target.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature().max_mana_value(3)).optional()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: strings(&["Warrior"]),
                        ..Default::default()
                    }),
                ),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("When Worf enters, for each opponent, gain control of up to one target creature that player controls with mana value 3 or less until end of turn. Untap those creatures. Until end of turn, they become Warriors in addition to their other types and gain haste."),
    )
}
