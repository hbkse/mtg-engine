use crate::ids::AGONIZING_DEMISE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Agonizing Demise: Kicker {1}{R}
// Destroy target nonblack creature. It can't be regenerated. If this spell was kicked, Agonizing Demise deals damage equal to that creature's power to the creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AGONIZING_DEMISE, "Agonizing Demise", "{3}{B}")
        .with_ability(Ability::kicker("{1}{R}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::seq(vec![
                Effect::destroy_no_regeneration(Objects::Target(0)),
                // Rule 608.2h: its power as it last existed, if it's gone.
                Effect::when(
                    Condition::Kicked,
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        },
                    },
                ),
            ]),
        )
}
