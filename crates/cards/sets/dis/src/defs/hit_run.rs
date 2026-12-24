use crate::helpers::*;
use crate::ids::HIT_RUN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hit // Run
// Hit ({1}{B}{R}, Instant): Target player sacrifices an artifact or creature of their choice. Hit deals damage to that player equal to that permanent's mana value.
// Run ({3}{R}{G}, Instant): Attacking creatures you control get +1/+0 until end of turn for each other attacking creature.
pub fn card() -> CardDefinition {
    let id = HIT_RUN;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Hit", "{1}{B}{R}").spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Creature]),
                    count: Amount::Fixed(1),
                }
                .named("sacrificed"),
                // Rule 608.2h: its mana value as it last existed.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("sacrificed"),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        ),
        CardDefinition::instant(id, "Run", "{3}{R}{G}").spell(
            vec![],
            // Rule 608.2h: counted once as it resolves; each gets the other
            // attackers' number.
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().you_control().attacking()),
                power: Amount::Plus(Box::new(count(ObjectFilter::creature().attacking())), -1),
                toughness: Amount::Fixed(0),
            },
        ),
    )
}
