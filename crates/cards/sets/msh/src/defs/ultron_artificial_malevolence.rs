use crate::helpers::*;
use crate::ids::ULTRON_ARTIFICIAL_MALEVOLENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Ultron, Artificial Malevolence: Whenever another nontoken artifact you control enters, you may pay {2}. If you do, create a token that's a copy of it. If the token isn't a creature, it becomes a 2/2 Robot Villain creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTRON_ARTIFICIAL_MALEVOLENCE,
        "Ultron, Artificial Malevolence",
        "{3}",
        &["Robot", "Villain"],
        2,
        4,
    )
    .also_type(Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(Artifact)
                    .token(false)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::Triggering,
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: false,
}.named("created"),
                    // Not a copy exception: an effect on the token after it's
                    // created, so it isn't copiable (707.2).
                    Effect::when(
                        Condition::Not(Box::new(Condition::Matches {
                            what: Objects::named("created"),
                            filter: ObjectFilter::creature(),
                        })),
                        Effect::Continuous {
                            what: Objects::named("created"),
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_types: vec![Creature],
                                add_subtypes: strings(&["Robot", "Villain"]),
                                set_base_pt: Some((2, 2)),
                                ..Default::default()
                            }),
                            until_end_of_turn: false,
                        },
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever another nontoken artifact you control enters, you may pay {2}. If you do, create a token that's a copy of it. If the token isn't a creature, it becomes a 2/2 Robot Villain creature in addition to its other types."),
    )
}
