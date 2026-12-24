use crate::ids::ANGRATH_MINOTAUR_PIRATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Angrath, Minotaur Pirate: +2: Angrath deals 1 damage to target opponent or planeswalker and each creature that player or that planeswalker's controller controls.
// −3: Return target Pirate card from your graveyard to the battlefield.
// −11: Destroy all creatures target opponent controls. Angrath deals damage to that player equal to their total power.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ANGRATH_MINOTAUR_PIRATE,
        "Angrath, Minotaur Pirate",
        "{4}{B}{R}",
        "Angrath",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
            ]))],
            // Rule 120.4d: one instruction, all the damage dealt at once.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Target(0),
                    DamageTo::Each(
                        ObjectFilter::creature().controlled_by_target_or_its_controller(0),
                    ),
                ]),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("+2: Angrath deals 1 damage to target opponent or planeswalker and each creature that player or that planeswalker's controller controls."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Pirate"),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("−3: Return target Pirate card from your graveyard to the battlefield."),
    )
    .with_ability(
        Ability::loyalty(
            -11,
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                // Rule 608.2h: their total power before the creatures are destroyed.
                Effect::SetX(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                    what: Aggregate::TotalPower,
                }),
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().controlled_by_target(0),
                )),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Target(0)),
                    amount: Amount::X,
                },
            ]),
        )
        .with_text("−11: Destroy all creatures target opponent controls. Angrath deals damage to that player equal to their total power."),
    )
}
