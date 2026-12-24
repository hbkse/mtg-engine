use crate::helpers::*;
use crate::ids::OBUUN_MUL_DAYA_ANCESTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Obuun, Mul Daya Ancestor: At the beginning of combat on your turn, up to one target land you control becomes an X/X Elemental creature with trample and haste until end of turn, where X is Obuun's power. It's still a land.
// Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        OBUUN_MUL_DAYA_ANCESTOR,
        "Obuun, Mul Daya Ancestor",
        "{1}{R}{G}{W}",
        &["Elf", "Spirit"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )
            .optional()],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: "it's still a land".
                        add_subtypes: vec!["Elemental".into()],
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Trample),
                            Ability::Keyword(Keyword::Haste),
                        ],
                        ..Default::default()
                    }),
                ),
                // X is Obuun's power as this resolves (or as it last existed,
                // rule 608.2h).
                Effect::set_base_power_toughness(Objects::Target(0), power(), power(), true),
            ]),
        )
        .with_text("At the beginning of combat on your turn, up to one target land you control becomes an X/X Elemental creature with trample and haste until end of turn, where X is Obuun's power. It's still a land."),
    )
    .with_ability(
        Ability::triggered(landfall(), vec![TargetSpec::creature()], plus_counter(0))
            .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature."),
    )
}
