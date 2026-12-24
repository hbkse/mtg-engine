use crate::helpers::*;
use crate::ids::SPIRIT_FLARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spirit Flare: Tap target untapped creature you control. If you do, it deals damage equal to its power to target attacking or blocking creature an opponent controls.
// Flashback—{1}{W}, Pay 3 life. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPIRIT_FLARE, "Spirit Flare", "{3}{W}")
        .spell(
            vec![
                TargetSpec::object(creatures_you_control().tapped(false)),
                TargetSpec::object(opponents_creature().in_combat()).separate_word(),
            ],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)).named("tapped"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("tapped"),
                        filter: ObjectFilter::creature(),
                    },
                    Effect::DealDamage {
                        from: Objects::Target(0),
                        to: DamageTo::Target(1),
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        },
                    },
                ),
            ]),
        )
        .with_ability(Ability::flashback("{1}{W}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::PayLife(3)))
}
