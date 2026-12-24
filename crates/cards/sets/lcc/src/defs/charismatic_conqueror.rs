use crate::helpers::*;
use crate::ids::CHARISMATIC_CONQUEROR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Charismatic Conqueror: Vigilance
// Whenever an artifact or creature an opponent controls enters untapped, they may tap that permanent. If they don't, you create a 1/1 white Vampire creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARISMATIC_CONQUEROR,
        "Charismatic Conqueror",
        "{1}{W}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::enters(artifact_or_creature().opponent_controls().tapped(false)),
            vec![],
            // "They": the opponent it entered under the control of, whoever
            // controls it now.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Perform {
                        effect: Box::new(Effect::Tap(Objects::Triggering)),
                        // Already tapped, or gone: they can't tap it. (Inside
                        // `any_of`, "it" is only the permanent as it is now,
                        // never as it last existed.)
                        payable: Some(one_exists(
                            ObjectFilter::permanent()
                                .tapped(false)
                                .any_of(vec![
                                    ObjectFilter::permanent()
                                        .with(Predicate::Is(Objects::Triggering)),
                                ]),
                        )),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::create_tokens(
                        token("lcc", token_ids::VAMPIRE_1_1_WHITE),
                        1,
                    ))),
                }),
            },
        )
        .with_text("Whenever an artifact or creature an opponent controls enters untapped, they may tap that permanent. If they don't, you create a 1/1 white Vampire creature token with lifelink."),
    )
}
