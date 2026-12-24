use crate::ids::CHANDRA_TORCH_OF_DEFIANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra, Torch of Defiance: +1: Exile the top card of your library. You may cast that card. If you don't, Chandra deals 2 damage to each opponent. +1: Add {R}{R}. −3: Chandra deals 4 damage to target creature. −7: You get an emblem with "Whenever you cast a spell, this emblem deals 5 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_TORCH_OF_DEFIANCE,
        "Chandra, Torch of Defiance",
        "{2}{R}{R}",
        "Chandra",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                    free: false,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                }.named("cast"),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("cast"),
                        n: 0,
                    },
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Fixed(2),
                    },
                ),
            ]),
        )
        .with_text("+1: Exile the top card of your library. You may cast that card. If you don't, Chandra deals 2 damage to each opponent."),
    )
    .with_ability(
        // Rule 605.1a: a loyalty ability is never a mana ability, so
        // this one uses the stack.
        Ability::loyalty(1, vec![], Effect::produce(mtg_engine_core::effect::ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])))
            .with_text("+1: Add {R}{R}."),
    )
    .with_ability(
        Ability::loyalty(-3, vec![TargetSpec::creature()], Effect::damage(4, 0))
            .with_text("−3: Chandra deals 4 damage to target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: mtg_engine_core::effect::PlayerRef::Controller,
                abilities: vec![
                    Ability::triggered(
                        Trigger::you_cast(ObjectFilter::spell()),
                        vec![TargetSpec::any_target()],
                        Effect::damage(5, 0),
                    )
                    .with_text("Whenever you cast a spell, this emblem deals 5 damage to any target."),
                ],
            },
        )
        .with_text("−7: You get an emblem with \"Whenever you cast a spell, this emblem deals 5 damage to any target.\""),
    )
}
