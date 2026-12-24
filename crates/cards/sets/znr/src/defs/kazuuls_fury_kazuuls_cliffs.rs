use crate::ids::KAZUULS_FURY_KAZUULS_CLIFFS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Kazuul's Fury: As an additional cost to cast this spell, sacrifice a creature.
// Kazuul's Fury deals damage equal to the sacrificed creature's power to any target.
// // Kazuul's Cliffs: This land enters tapped.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KAZUULS_FURY_KAZUULS_CLIFFS, "Kazuul's Fury", "{2}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![TargetSpec::any_target()],
            // Rule 608.2h: its power as it last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            },
        )
        .with_modal_back_face(
            CardDefinition::land(KAZUULS_FURY_KAZUULS_CLIFFS, "Kazuul's Cliffs")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Red)),
        )
}
