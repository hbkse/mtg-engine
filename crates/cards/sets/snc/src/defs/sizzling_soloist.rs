use crate::helpers::*;
use crate::ids::SIZZLING_SOLOIST;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sizzling Soloist: Alliance — Whenever another creature you control enters, target creature an opponent controls can't block this turn. If this is the second time this ability has resolved this turn, that creature attacks during its controller's next combat phase if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIZZLING_SOLOIST,
        "Sizzling Soloist",
        "{3}{R}",
        &["Human", "Citizen"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    // Rules 508.1d / 611.2a: a requirement during that
                    // player's next combat phase.
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::DuringNextCombatPhase(
                            PlayerRef::ControllerOfTarget(0),
                        ),
                        effect: Box::new(Effect::restrict(
                            Objects::Target(0),
                            Restriction::AttacksEachCombatIfAble,
                        )),
                    },
                ),
            ]),
        )
        .with_text("Alliance — Whenever another creature you control enters, target creature an opponent controls can't block this turn. If this is the second time this ability has resolved this turn, that creature attacks during its controller's next combat phase if able."),
    )
}
