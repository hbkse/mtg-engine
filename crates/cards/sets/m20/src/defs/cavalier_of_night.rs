use crate::helpers::*;
use crate::ids::CAVALIER_OF_NIGHT;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Cavalier of Night: Lifelink
// When this creature enters, you may sacrifice another creature. When you do, destroy target creature an opponent controls.
// When this creature dies, return target creature card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVALIER_OF_NIGHT,
        "Cavalier of Night",
        "{2}{B}{B}{B}",
        &["Elemental", "Knight"],
        4,
        5,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Rule 603.12: a reflexive trigger, reached only if the
            // sacrifice happened.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control().other(),
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature().opponent_controls()],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may sacrifice another creature. When you do, destroy target creature an opponent controls."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this creature dies, return target creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
