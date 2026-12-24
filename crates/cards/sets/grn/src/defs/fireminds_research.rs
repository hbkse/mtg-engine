use crate::helpers::*;
use crate::ids::FIREMINDS_RESEARCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Firemind's Research: Whenever you cast an instant or sorcery spell, put a charge counter on this enchantment.
// {1}{U}, Remove two charge counters from this enchantment: Draw a card.
// {1}{R}, Remove five charge counters from this enchantment: It deals 5 damage to any target.
pub fn card() -> CardDefinition {
    let charge = || CounterKind::Named("charge".into());
    CardDefinition::enchantment(FIREMINDS_RESEARCH, "Firemind's Research", "{U}{R}")
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                put_counters(Objects::This, charge(), 1),
            )
            .with_text("Whenever you cast an instant or sorcery spell, put a charge counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{U}"),
                    Cost::RemoveCounters {
                        counter: charge(),
                        count: 2,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}{U}, Remove two charge counters from this enchantment: Draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{R}"),
                    Cost::RemoveCounters {
                        counter: charge(),
                        count: 5,
                    },
                ],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(5),
                },
            )
            .with_text("{1}{R}, Remove five charge counters from this enchantment: It deals 5 damage to any target."),
        )
}
