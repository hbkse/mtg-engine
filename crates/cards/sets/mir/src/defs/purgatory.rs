use crate::helpers::*;
use crate::ids::PURGATORY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Purgatory: Whenever a nontoken creature is put into your graveyard from the battlefield, exile that card.
// At the beginning of your upkeep, you may pay {4} and 2 life. If you do, return a card exiled with this enchantment to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PURGATORY, "Purgatory", "{2}{W}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::creature().token(false).you_own(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::ExileWithSource(Objects::Triggering),
            )
            .with_text("Whenever a nontoken creature is put into your graveyard from the battlefield, exile that card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{4}"),
                        life: 2,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::card_in_exile().exiled_with_source(),
                            1,
                        )
                        .named("chosen"),
                        Effect::put_onto_battlefield(Objects::named("chosen")),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your upkeep, you may pay {4} and 2 life. If you do, return a card exiled with this enchantment to the battlefield."),
        )
}
