use crate::ids::AURORA_SHIFTER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Aurora Shifter: Whenever this creature deals combat damage to a player, you get that many {E}.
// At the beginning of combat on your turn, you may pay {E}{E}. When you do, this creature becomes a copy of another target creature you control, except it has this ability and "Whenever this creature deals combat damage to a player, you get that many {E}."
pub fn card() -> CardDefinition {
    let energy_for_damage = || {
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::energy(PlayerRef::Controller, Amount::EventAmount),
        )
        .with_text("Whenever this creature deals combat damage to a player, you get that many {E}.")
    };
    CardDefinition::creature(
        AURORA_SHIFTER,
        "Aurora Shifter",
        "{1}{U}",
        &["Shapeshifter"],
        1,
        3,
    )
    .with_ability(energy_for_damage())
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(2),
                },
                // Rule 603.12: the target is chosen once it's been paid.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        ObjectFilter::creature().you_control().other(),
                    )],
                    // Rule 707.9a: "this ability" is this whole ability, not
                    // the reflexive one.
                    effect: Box::new(Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::Target(0),
                        except: CopyExceptions {
                            add_abilities: vec![energy_for_damage()],
                            ..CopyExceptions::default()
                        },
                        keep_this_ability: true,
                        until_end_of_turn: false,
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {E}{E}. When you do, this creature becomes a copy of another target creature you control, except it has this ability and \"Whenever this creature deals combat damage to a player, you get that many {E}.\""),
    )
}
