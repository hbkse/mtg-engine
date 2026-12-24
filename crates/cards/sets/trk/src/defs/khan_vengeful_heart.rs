use crate::helpers::*;
use crate::ids::KHAN_VENGEFUL_HEART;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::FilterZone;

// Khan, Vengeful Heart: When Khan enters, you may sacrifice another creature or artifact. If you do, draw two cards.
// You may cast this card from exile.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHAN_VENGEFUL_HEART,
        "Khan, Vengeful Heart",
        "{2}{B}{B}",
        &["Human", "Warrior"],
        5,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: artifact_or_creature().you_control().other(),
            },
            then: Some(Box::new(Effect::draw(2))),
            otherwise: None,
        })
        .with_text("When Khan enters, you may sacrifice another creature or artifact. If you do, draw two cards."),
    )
    .with_ability(Ability::may_cast_this_from(FilterZone::Exile))
}
