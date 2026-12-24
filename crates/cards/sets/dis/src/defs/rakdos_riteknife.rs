use crate::helpers::*;
use crate::ids::RAKDOS_RITEKNIFE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rakdos Riteknife: Equipped creature gets +1/+0 for each blood counter on this Equipment and has "{T}, Sacrifice a creature: Put a blood counter on Rakdos Riteknife."
// {B}{R}, Sacrifice this Equipment: Target player sacrifices a permanent of their choice for each blood counter on this Equipment.
// Equip {2}
pub fn card() -> CardDefinition {
    let blood = || CounterKind::Named("blood".into());
    CardDefinition::equipment(RAKDOS_RITEKNIFE, "Rakdos Riteknife", "{2}", "{2}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(blood()),
            },
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![
                        Cost::Tap,
                        Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
                    ],
                    vec![],
                    put_counters(
                        Objects::Matching(ObjectFilter::permanent().granting_source()),
                        blood(),
                        1,
                    ),
                )
                .with_text("{T}, Sacrifice a creature: Put a blood counter on Rakdos Riteknife."),
            ),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{B}{R}"), Cost::SacrificeThis],
                vec![TargetSpec::player()],
                // Rule 608.2h: the counters it had as it last existed.
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::permanent(),
                    count: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Counters(blood()),
                    },
                },
            )
            .with_text("{B}{R}, Sacrifice this Equipment: Target player sacrifices a permanent of their choice for each blood counter on this Equipment."),
        )
}
