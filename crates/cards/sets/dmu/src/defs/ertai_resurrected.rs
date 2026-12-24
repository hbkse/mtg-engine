use crate::ids::ERTAI_RESURRECTED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Ertai Resurrected: Flash
// When Ertai Resurrected enters, choose up to one —
// • Counter target spell, activated ability, or triggered ability. Its controller draws a card.
// • Destroy another target creature or planeswalker. Its controller draws a card.
pub fn card() -> CardDefinition {
    let its_controller_draws = || Effect::DrawCards {
        player: PlayerRef::ControllerOfTarget(0),
        count: 1.into(),
    };
    CardDefinition::creature(
        ERTAI_RESURRECTED,
        "Ertai Resurrected",
        "{2}{U}{B}",
        &["Phyrexian", "Human", "Wizard"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                        TargetFilter::Object(ObjectFilter::spell()),
                        TargetFilter::stack_ability(ControllerFilter::Any),
                    ]))],
                    Effect::seq(vec![Effect::counter(0), its_controller_draws()]),
                ),
                (
                    vec![TargetSpec::creature_or_planeswalker().other()],
                    Effect::seq(vec![
                        Effect::Destroy(Objects::Target(0)),
                        its_controller_draws(),
                    ]),
                ),
            ],
            false,
        )
        .choosing_up_to()
        .with_text("When Ertai Resurrected enters, choose up to one —\n• Counter target spell, activated ability, or triggered ability. Its controller draws a card.\n• Destroy another target creature or planeswalker. Its controller draws a card."),
    )
}
