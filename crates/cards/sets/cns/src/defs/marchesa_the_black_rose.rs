use crate::helpers::*;
use crate::ids::MARCHESA_THE_BLACK_ROSE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Marchesa, the Black Rose: Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
// Other creatures you control have dethrone.
// Whenever a creature you control with a +1/+1 counter on it dies, return that card to the battlefield under your control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARCHESA_THE_BLACK_ROSE,
        "Marchesa, the Black Rose",
        "{1}{U}{B}{R}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::dethrone())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::dethrone()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
            vec![],
            at_next_end_step(Effect::PutOntoBattlefield {
                what: Objects::Triggering,
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            }),
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it dies, return that card to the battlefield under your control at the beginning of the next end step."),
    )
}
