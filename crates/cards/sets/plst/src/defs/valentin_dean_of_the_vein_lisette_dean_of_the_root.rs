use crate::helpers::*;
use crate::ids::VALENTIN_DEAN_OF_THE_VEIN_LISETTE_DEAN_OF_THE_ROOT;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Valentin, Dean of the Vein: Menace, lifelink
// If a nontoken creature an opponent controls would die, exile it instead. When you do, you may pay {2}. If you do, create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
// // Lisette, Dean of the Root: Whenever you gain life, you may pay {1}. If you do, put a +1/+1 counter on each creature you control and those creatures gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALENTIN_DEAN_OF_THE_VEIN_LISETTE_DEAN_OF_THE_ROOT,
        "Valentin, Dean of the Vein",
        "{B}",
        &["Vampire", "Warlock"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace, Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: opponents_creature().token(false),
        },
        instead: Instead::ExileWithSource(Some(Box::new(Effect::ReflexiveTrigger {
            targets: vec![],
            effect: Box::new(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token(
                        "stx",
                        token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                    ),
                    1,
                ))),
                otherwise: None,
            }),
        }))),
    }))
    .with_modal_back_face(
        CardDefinition::creature(
            VALENTIN_DEAN_OF_THE_VEIN_LISETTE_DEAN_OF_THE_ROOT,
            "Lisette, Dean of the Root",
            "{2}{G}{G}",
            &["Human", "Druid"],
            4,
            4,
        )
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        plus_one(Objects::Matching(creatures_you_control()), 1),
                        Effect::gain_keyword(
                            Objects::Matching(creatures_you_control()),
                            Keyword::Trample,
                        ),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you gain life, you may pay {1}. If you do, put a +1/+1 counter on each creature you control and those creatures gain trample until end of turn."),
        ),
    )
}
