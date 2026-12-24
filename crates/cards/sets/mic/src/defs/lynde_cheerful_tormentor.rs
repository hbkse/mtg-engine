use crate::helpers::*;
use crate::ids::LYNDE_CHEERFUL_TORMENTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Lynde, Cheerful Tormentor: Deathtouch
// Whenever a Curse is put into your graveyard from the battlefield, return it to the battlefield attached to you at the beginning of the next end step.
// At the beginning of your upkeep, you may attach a Curse attached to you to one of your opponents. If you do, draw two cards.
pub fn card() -> CardDefinition {
    let curse = || ObjectFilter::permanent().subtype("Curse");
    CardDefinition::creature(
        LYNDE_CHEERFUL_TORMENTOR,
        "Lynde, Cheerful Tormentor",
        "{1}{U}{B}{R}",
        &["Human", "Warlock"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(curse().you_own()),
            vec![],
            at_next_end_step(Effect::put_onto_battlefield_attached_to_player(
                Objects::Triggering,
                PlayerRef::Controller,
            )),
        )
        .with_text("Whenever a Curse is put into your graveyard from the battlefield, return it to the battlefield attached to you at the beginning of the next end step."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                // Choosing none is not doing it ("you may").
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: curse().with(Predicate::AttachedToPlayer(ControllerFilter::You)),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("curse"),
                Effect::attach_to_an_opponent(Objects::named("curse")).named("attached"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("attached"),
                        n: 1,
                    },
                    Effect::draw(2),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, you may attach a Curse attached to you to one of your opponents. If you do, draw two cards."),
    )
}
