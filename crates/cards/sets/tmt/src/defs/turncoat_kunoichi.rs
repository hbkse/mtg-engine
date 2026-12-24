use crate::ids::TURNCOAT_KUNOICHI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Turncoat Kunoichi: Sneak {2}{W}{B} (You may cast this spell for {2}{W}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. It enters tapped and attacking.)
// When this creature enters, choose target creature an opponent controls. Exile that creature until this creature leaves the battlefield. If this creature's sneak cost was paid, instead exile the chosen creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TURNCOAT_KUNOICHI,
        "Turncoat Kunoichi",
        "{2}{W}",
        &["Mutant", "Ninja", "Fox"],
        3,
        2,
    )
    .with_ability(Ability::sneak("{2}{W}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::if_else(
                Condition::AlternativeCostPaid(AlternativeCost::Sneak),
                Effect::exile(Objects::Target(0)),
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            ),
        )
        .with_text("When this creature enters, choose target creature an opponent controls. Exile that creature until this creature leaves the battlefield. If this creature's sneak cost was paid, instead exile the chosen creature."),
    )
}
