use crate::helpers::*;
use crate::ids::LAUGHING_JASPER_FLINT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CharacteristicChanges, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::{ControllerFilter, Predicate, TargetSpec};

// Laughing Jasper Flint: Creatures you control but don't own are Mercenaries in addition to their other types.
// At the beginning of your upkeep, exile the top X cards of target opponent's library, where X is the number of outlaws you control. Until end of turn, you may cast spells from among those cards, and mana of any type can be spent to cast those spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAUGHING_JASPER_FLINT,
        "Laughing Jasper Flint",
        "{1}{B}{R}",
        &["Lizard", "Rogue"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: creatures_you_control().with(!Predicate::Owner(ControllerFilter::You)),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Mercenary".into()],
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(mtg_engine_core::turn::Step::Upkeep, Who::You),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(count(outlaws_you_control())),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        any_mana: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, exile the top X cards of target opponent's library, where X is the number of outlaws you control. Until end of turn, you may cast spells from among those cards, and mana of any type can be spent to cast those spells."),
    )
}
