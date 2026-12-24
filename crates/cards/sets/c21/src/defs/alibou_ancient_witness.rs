use crate::helpers::*;
use crate::ids::ALIBOU_ANCIENT_WITNESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};
// Alibou, Ancient Witness: Other artifact creatures you control have haste.
// Whenever one or more artifact creatures you control attack, Alibou deals X damage to any target and you scry X, where X is the number of tapped artifacts you control.
pub fn card() -> CardDefinition {
    let artifact_creatures = || {
        ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .you_control()
    };
    CardDefinition::creature(ALIBOU_ANCIENT_WITNESS, "Alibou, Ancient Witness", "{3}{R}{W}", &["Golem"], 4, 5)
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(Ability::grant(
            artifact_creatures().other(),
            Keyword::Haste,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::attack_with(Who::You, artifact_creatures(), 1),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    // Rule 608.2h: X is determined once, before the damage.
                    Effect::SetX(count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control()
                            .tapped(true),
                    )),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::X,
                    },
                    Effect::scry(Amount::X),
                ]),
            )
            .with_text("Whenever one or more artifact creatures you control attack, Alibou deals X damage to any target and you scry X, where X is the number of tapped artifacts you control."),
        )
}
