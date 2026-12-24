use crate::helpers::*;
use crate::ids::THE_FALCON_AIRSHIP_RESTORED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Falcon, Airship Restored: Flying
// Whenever The Falcon deals combat damage to a player, you may sacrifice it. When you do, return target creature card from your graveyard to the battlefield.
// {4}{B}: Return this card from your graveyard to the battlefield tapped.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_FALCON_AIRSHIP_RESTORED, "The Falcon, Airship Restored", "{2}{B}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::attached_self(),
                    },
                    // Rule 603.12: a reflexive trigger, targeting after the
                    // sacrifice (ruling).
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever The Falcon deals combat damage to a player, you may sacrifice it. When you do, return target creature card from your graveyard to the battlefield."),
        )
        .with_ability(graveyard_ability(
            vec![mana("{4}{B}")],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            None,
            "{4}{B}: Return this card from your graveyard to the battlefield tapped.",
        ))
        .with_ability(Ability::crew(2))
}
