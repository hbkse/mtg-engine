use crate::helpers::*;
use crate::ids::OLIVIA_CRIMSON_BRIDE;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Haste},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Olivia, Crimson Bride: Flying, haste
// Whenever Olivia attacks, return target creature card from your graveyard to the battlefield tapped and attacking. It gains "When you don't control a legendary Vampire, exile this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLIVIA_CRIMSON_BRIDE,
        "Olivia, Crimson Bride",
        "{4}{B}{R}",
        &["Vampire", "Noble"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                }.named("entered"),
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
                Effect::Continuous {
                    what: Objects::named("entered"),
                    kind: ContinuousEffectKind::GainAbility(Box::new(
                        Ability::triggered(
                            Trigger::State(Condition::Not(Box::new(you_control_one(
                                ObjectFilter::permanent()
                                    .with_type(mtg_engine_core::card::CardType::Creature)
                                    .supertype(Supertype::Legendary)
                                    .subtype("Vampire")
                                    .you_control(),
                            )))),
                            vec![],
                            Effect::exile(Objects::This),
                        )
                        .with_text("When you don't control a legendary Vampire, exile this creature."),
                    )),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("Whenever Olivia attacks, return target creature card from your graveyard to the battlefield tapped and attacking. It gains \"When you don't control a legendary Vampire, exile this creature.\""),
    )
}
