use crate::helpers::*;
use crate::ids::OUTPOST_SIEGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Outpost Siege: As this enchantment enters, choose Khans or Dragons.
// • Khans — At the beginning of your upkeep, exile the top card of your library. Until end of turn, you may play that card.
// • Dragons — Whenever a creature you control leaves the battlefield, this enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OUTPOST_SIEGE, "Outpost Siege", "{3}{R}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::step_begins(Step::Upkeep, Who::You),
                        vec![],
                        Effect::seq(vec![
                            Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(1)) }).named("exiled"),
                            Effect::MayPlay {
                                what: Objects::named("exiled"),
                                choose: None,
                                until: PlayUntil::EndOfTurn,
                                free: false,
                                cast_only: false,
                                terms: Default::default(),
                            },
                        ]),
                    )
                    .with_text("At the beginning of your upkeep, exile the top card of your library. Until end of turn, you may play that card."),
                ),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::leaves_battlefield(creatures_you_control()),
                        vec![TargetSpec::any_target()],
                        Effect::damage(1, 0),
                    )
                    .with_text("Whenever a creature you control leaves the battlefield, this enchantment deals 1 damage to any target."),
                ),
            },
        ))
}
