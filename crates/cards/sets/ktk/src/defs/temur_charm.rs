use crate::helpers::*;
use crate::ids::TEMUR_CHARM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Temur Charm: Choose one —
// • Target creature you control gets +1/+1 until end of turn. It fights target creature you don't control.
// • Counter target spell unless its controller pays {3}.
// • Creatures with power 3 or less can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEMUR_CHARM, "Temur Charm", "{G}{U}{R}").modal(vec![
        (
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ]),
        ),
        (
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
        (
            vec![],
            // Rule 611.2c: a rules change covering creatures that arrive later.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().max_power(3),
                restriction: Restriction::CantBlock,
            })]),
        ),
    ])
}
