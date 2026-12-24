use crate::helpers::*;
use crate::ids::STILTZKIN_MOOGLE_MERCHANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Stiltzkin, Moogle Merchant: Lifelink
// {2}, {T}: Target opponent gains control of another target permanent you control. If they do, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STILTZKIN_MOOGLE_MERCHANT,
        "Stiltzkin, Moogle Merchant",
        "{W}",
        &["Moogle"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![
                TargetSpec::opponent(),
                TargetSpec::permanent().you_control().other(),
            ],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(1),
                    player: PlayerRef::Target(0),
                    until_end_of_turn: false,
                },
                // "If they do": check control actually changed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(1),
                        filter: ObjectFilter::permanent()
                            .controlled_by(ControllerFilter::TargetPlayer(0)),
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("{2}, {T}: Target opponent gains control of another target permanent you control. If they do, you draw a card."),
    )
}
