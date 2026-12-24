use crate::ids::TERROR_BALLISTA;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Terror Ballista: Menace
// Whenever this creature attacks, you may sacrifice another creature. When you do, destroy target creature an opponent controls.
// Unearth {3}{B}{B} ({3}{B}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERROR_BALLISTA,
        "Terror Ballista",
        "{7}",
        &["Construct"],
        5,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature().other(),
                },
                // Rule 603.12: a reflexive triggered ability.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        ObjectFilter::creature().opponent_controls(),
                    )],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may sacrifice another creature. When you do, destroy target creature an opponent controls."),
    )
    .with_ability(Ability::unearth("{3}{B}{B}"))
}
