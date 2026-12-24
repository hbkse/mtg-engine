use crate::helpers::{creatures_you_control, mana};
use crate::ids::HOPEFUL_INITIATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hopeful Initiate: Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// {2}{W}, Remove two +1/+1 counters from among creatures you control: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOPEFUL_INITIATE, "Hopeful Initiate", "{W}", &["Human", "Warlock"], 1, 2)
        .with_ability(Ability::training())
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{W}"),
                    Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, 2),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{2}{W}, Remove two +1/+1 counters from among creatures you control: Destroy target artifact or enchantment."),
        )
}
