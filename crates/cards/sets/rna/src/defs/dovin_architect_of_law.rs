use crate::ids::DOVIN_ARCHITECT_OF_LAW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Dovin, Architect of Law: +1: You gain 2 life and draw a card.
// −1: Tap target creature. It doesn't untap during its controller's next untap step.
// −9: Tap all permanents target opponent controls. That player skips their next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        DOVIN_ARCHITECT_OF_LAW,
        "Dovin, Architect of Law",
        "{4}{W}{U}",
        "Dovin",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![Effect::gain_life(2), Effect::draw(1)]),
        )
        .with_text("+1: You gain 2 life and draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            ]),
        )
        .with_text("−1: Tap target creature. It doesn't untap during its controller's next untap step."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Tap(Objects::Matching(
                    ObjectFilter::permanent().controlled_by_target(0),
                )),
                Effect::SkipNextStep {
                    player: PlayerRef::Target(0),
                    step: Step::Untap,
                },
            ]),
        )
        .with_text("−9: Tap all permanents target opponent controls. That player skips their next untap step."),
    )
}
