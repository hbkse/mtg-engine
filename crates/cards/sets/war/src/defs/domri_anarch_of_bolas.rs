use crate::helpers::*;
use crate::ids::DOMRI_ANARCH_OF_BOLAS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Domri, Anarch of Bolas: Creatures you control get +1/+0.
// +1: Add {R} or {G}. Creature spells you cast this turn can't be countered.
// −2: Target creature you control fights target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        DOMRI_ANARCH_OF_BOLAS,
        "Domri, Anarch of Bolas",
        "{1}{R}{G}",
        "Domri",
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_you_control(), 1, 0))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: vec![ManaType::Red, ManaType::Green],
                    count: 1,
                }),
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::cant_be_countered(
                        ObjectFilter::spell()
                            .with_type(CardType::Creature)
                            .you_control(),
                    ),
                )]),
            ]),
        )
        .with_text("+1: Add {R} or {G}. Creature spells you cast this turn can't be countered."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        .with_text("−2: Target creature you control fights target creature you don't control."),
    )
}
