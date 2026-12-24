use crate::helpers::*;
use crate::ids::TRENCH_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trench Behemoth: Return a land you control to its owner's hand: Untap this creature. It gains hexproof until end of turn.
// Landfall — Whenever a land you control enters, target creature an opponent controls attacks during its controller's next combat phase if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRENCH_BEHEMOTH,
        "Trench Behemoth",
        "{5}{U}{U}",
        &["Kraken"],
        7,
        7,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::return_permanent(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::This),
                Effect::gain_keyword(Objects::This, Keyword::Hexproof),
            ]),
        )
        .with_text("Return a land you control to its owner's hand: Untap this creature. It gains hexproof until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            // Rules 508.1d / 611.2a: a requirement during that player's next
            // combat phase.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::DuringNextCombatPhase(PlayerRef::ControllerOfTarget(0)),
                effect: Box::new(Effect::restrict(
                    Objects::Target(0),
                    Restriction::AttacksEachCombatIfAble,
                )),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, target creature an opponent controls attacks during its controller's next combat phase if able."),
    )
}
