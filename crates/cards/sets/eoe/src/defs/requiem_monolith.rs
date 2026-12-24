use crate::ids::REQUIEM_MONOLITH;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Requiem Monolith: {T}: Until end of turn, target creature gains "Whenever this creature is dealt damage, you draw that many cards and lose that much life." That creature's controller may have this artifact deal 1 damage to it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(REQUIEM_MONOLITH, "Requiem Monolith", "{2}{B}").with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                // "You" in the granted ability is the creature's controller
                // (rule 113.8: the controller of a permanent's ability).
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::triggered(
                        Trigger::dealt_damage(ObjectFilter::attached_self()),
                        vec![],
                        Effect::seq(vec![
                            Effect::DrawCards {
                                player: PlayerRef::Controller,
                                count: Amount::EventAmount,
                            },
                            Effect::LoseLife {
                                player: PlayerRef::Controller,
                                amount: Amount::EventAmount,
                            },
                        ]),
                    )
                    .with_text("Whenever this creature is dealt damage, you draw that many cards and lose that much life."),
                ),
                // Rule 608.2d: that creature's controller chooses as it resolves.
                Effect::ChosenBy {
                    chooser: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Fixed(1),
                        }),
                    }),
                },
            ]),
        )
        .with_text("{T}: Until end of turn, target creature gains \"Whenever this creature is dealt damage, you draw that many cards and lose that much life.\" That creature's controller may have this artifact deal 1 damage to it. Activate only as a sorcery."),
    )
}
