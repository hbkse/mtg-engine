use crate::ids::ANGELIC_RENEWAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Angelic Renewal: Whenever a creature is put into your graveyard from the battlefield, you may sacrifice this enchantment. If you do, return that card to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANGELIC_RENEWAL, "Angelic Renewal", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_own()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::put_onto_battlefield(Objects::Triggering))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature is put into your graveyard from the battlefield, you may sacrifice this enchantment. If you do, return that card to the battlefield."),
    )
}
