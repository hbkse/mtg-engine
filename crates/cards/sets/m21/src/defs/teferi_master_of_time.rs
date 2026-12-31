use crate::helpers::*;
use crate::ids::TEFERI_MASTER_OF_TIME;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Teferi, Master of Time: You may activate loyalty abilities of Teferi on any player's turn any time you could cast an instant.
// +1: Draw a card, then discard a card.
// −3: Target creature you don't control phases out. (Treat it and anything attached to it as though they don't exist until its controller's next turn.)
// −10: Take two extra turns after this one.
pub fn card() -> CardDefinition {
    let extra_turn = || Effect::ExtraTurn {
        player: PlayerRef::Controller,
        rules: vec![],
    };
    CardDefinition::planeswalker(
        TEFERI_MASTER_OF_TIME,
        "Teferi, Master of Time",
        "{2}{U}{U}",
        "Teferi",
        3,
    )
    .legendary()
    // An exception to rule 606.3's timing (the once-each-turn limit stays).
    .with_ability(Ability::Static(
        StaticAbility::LoyaltyAbilitiesAtInstantSpeed {
            filter: ObjectFilter::attached_self(),
        },
    ))
    .with_ability(
        Ability::loyalty(1, vec![], draw_then_discard(1, 1))
            .with_text("+1: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(ObjectFilter::creature().with(
                Predicate::Not(Box::new(Predicate::Controller(ControllerFilter::You))),
            ))],
            Effect::phase_out(Objects::Target(0)),
        )
        .with_text("−3: Target creature you don't control phases out."),
    )
    .with_ability(
        Ability::loyalty(-10, vec![], Effect::seq(vec![extra_turn(), extra_turn()]))
            .with_text("−10: Take two extra turns after this one."),
    )
}
