use crate::helpers::*;
use crate::ids::STIR_THE_PRIDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Stir the Pride: Choose one —
// • Creatures you control get +2/+2 until end of turn.
// • Until end of turn, creatures you control gain "Whenever this creature deals damage, you gain that much life."
// Entwine {1}{W} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STIR_THE_PRIDE, "Stir the Pride", "{4}{W}")
        .with_ability(Ability::entwine("{1}{W}"))
        .modal(vec![
            (vec![], pump_team(2, 2)),
            (
                vec![],
                Effect::gain_ability(
                    Objects::Matching(creatures_you_control()),
                    Ability::triggered(
                        Trigger::deals_damage(
                            ObjectFilter::attached_self(),
                            None,
                            DamageRecipient::Anything,
                        ),
                        vec![],
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::EventAmount,
                        },
                    )
                    .with_text("Whenever this creature deals damage, you gain that much life."),
                ),
            ),
        ])
}
