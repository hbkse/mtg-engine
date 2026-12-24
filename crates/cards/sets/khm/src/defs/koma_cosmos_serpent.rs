use crate::helpers::*;
use crate::ids::KOMA_COSMOS_SERPENT;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, Keyword, Restriction, SpellMode, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Koma, Cosmos Serpent: This spell can't be countered.
// At the beginning of each upkeep, create a 3/3 blue Serpent creature token named Koma's Coil.
// Sacrifice another Serpent: Choose one —
// • Tap target permanent. Its activated abilities can't be activated this turn.
// • Koma gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOMA_COSMOS_SERPENT,
        "Koma, Cosmos Serpent",
        "{3}{G}{G}{U}{U}",
        &["Serpent"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::create_tokens(token("khm", token_ids::KOMAS_COIL), 1),
        )
        .with_text("At the beginning of each upkeep, create a 3/3 blue Serpent creature token named Koma's Coil."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![TargetSpec::object(ObjectFilter::permanent())],
                    Effect::seq(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::restrict(
                            Objects::Target(0),
                            Restriction::abilities_cant_be_activated(),
                        ),
                    ]),
                ),
                SpellMode::new(
                    vec![],
                    Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                ),
            ],
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .subtype("Serpent")
                        .you_control()
                        .other(),
                )],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("Sacrifice another Serpent: Choose one —"),
    )
}
