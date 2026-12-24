use crate::ids::EXPEL_THE_UNWORTHY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Expel the Unworthy: Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
// Choose target creature with mana value 3 or less. If this spell was kicked, instead choose target creature. Exile the chosen creature, then its controller gains life equal to its mana value.
pub fn card() -> CardDefinition {
    // Rule 601.2c: unkicked, the target is a creature with mana value 3 or
    // less; kicked, any creature.
    CardDefinition::sorcery(EXPEL_THE_UNWORTHY, "Expel the Unworthy", "{1}{W}")
        .with_ability(Ability::kicker("{2}{W}"))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::creature().max_mana_value(3)).unless_kicked(),
                TargetSpec::creature().if_kicked(),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // Rule 608.2h: its mana value as it last existed.
                Effect::GainLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
}
