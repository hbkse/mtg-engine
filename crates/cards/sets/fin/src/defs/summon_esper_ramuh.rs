use crate::helpers::*;
use crate::ids::SUMMON_ESPER_RAMUH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Summon: Esper Ramuh: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Judgment Bolt — This creature deals damage equal to the number of noncreature, nonland cards in your graveyard to target creature an opponent controls.
// II, III — Wizards you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_ESPER_RAMUH, "Summon: Esper Ramuh", "{2}{R}{R}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Wizard"])
        .with_pt(3, 3)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature().opponent_controls()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .not_type(CardType::Creature)
                            .not_type(CardType::Land),
                    ),
                },
            )
            .with_text("I — Judgment Bolt — This creature deals damage equal to the number of noncreature, nonland cards in your graveyard to target creature an opponent controls."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                pump_all(
                    ObjectFilter::permanent().you_control().subtype("Wizard"),
                    Amount::Fixed(1),
                ),
            )
            .with_text("II, III — Wizards you control get +1/+0 until end of turn."),
        )
}
