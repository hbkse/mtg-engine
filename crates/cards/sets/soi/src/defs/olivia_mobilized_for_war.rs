use crate::helpers::*;
use crate::ids::OLIVIA_MOBILIZED_FOR_WAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::ContinuousEffectKind;

// Olivia, Mobilized for War: Flying
// Whenever another creature you control enters, you may discard a card. If you do, put a +1/+1 counter on that creature, it gains haste until end of turn, and it becomes a Vampire in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLIVIA_MOBILIZED_FOR_WAR,
        "Olivia, Mobilized for War",
        "{1}{B}{R}",
        &["Vampire", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::seq(vec![
                    plus_one_counter_on(Objects::Triggering),
                    Effect::gain_keyword(Objects::Triggering, Keyword::Haste),
                    Effect::Continuous {
                        what: Objects::Triggering,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Vampire".into()],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever another creature you control enters, you may discard a card. If you do, put a +1/+1 counter on that creature, it gains haste until end of turn, and it becomes a Vampire in addition to its other types."),
    )
}
