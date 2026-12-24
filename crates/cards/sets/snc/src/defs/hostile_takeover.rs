use crate::ids::HOSTILE_TAKEOVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hostile Takeover: Up to one target creature has base power and toughness 1/1 until end of turn. Up to one other target creature has base power and toughness 4/4 until end of turn. Then Hostile Takeover deals 3 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOSTILE_TAKEOVER, "Hostile Takeover", "{2}{U}{B}{R}").spell(
        vec![
            TargetSpec::creature().optional(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)).optional(),
        ],
        Effect::seq(vec![
            Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Fixed(1),
                Amount::Fixed(1),
                true,
            ),
            Effect::set_base_power_toughness(
                Objects::Target(1),
                Amount::Fixed(4),
                Amount::Fixed(4),
                true,
            ),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(3),
            },
        ]),
    )
}
