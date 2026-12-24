use crate::helpers::*;
use crate::ids::LIM_DUL_THE_NECROMANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CharacteristicChanges, Condition, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lim-Dûl the Necromancer: Whenever a creature an opponent controls dies, you may pay {1}{B}. If you do, return that card to the battlefield under your control. If it's a creature, it's a Zombie in addition to its other creature types.
// {1}{B}: Regenerate target Zombie.
pub fn card() -> CardDefinition {
    let zombie = || CharacteristicChanges {
        add_subtypes: vec!["Zombie".into()],
        ..Default::default()
    };
    CardDefinition::creature(
        LIM_DUL_THE_NECROMANCER,
        "Lim-Dûl the Necromancer",
        "{5}{B}{B}",
        &["Human", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse("{1}{B}").unwrap(),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    // Rule 611.2e: a creature card is a Zombie as it enters.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .for_any_player(),
                        },
                        Effect::EntersWith {
                            what: Objects::Triggering,
                            changes: zombie(),
                        },
                    ),
                    Effect::put_onto_battlefield(Objects::Triggering).named("entered"),
                    // "If it's a creature": what another effect makes one, too.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("entered"),
                            filter: ObjectFilter::creature().not_subtype("Zombie"),
                        },
                        Effect::Continuous {
                            what: Objects::named("entered"),
                            kind: ContinuousEffectKind::Characteristics(zombie()),
                            until_end_of_turn: false,
                        },
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature an opponent controls dies, you may pay {1}{B}. If you do, return that card to the battlefield under your control. If it's a creature, it's a Zombie in addition to its other creature types."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            // Rule 109.2: any Zombie permanent.
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Zombie"),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{1}{B}: Regenerate target Zombie."),
    )
}
