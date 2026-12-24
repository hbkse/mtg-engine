use crate::ids::ICHOR_WELLSPRING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ichor Wellspring: When this artifact enters or is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ICHOR_WELLSPRING, "Ichor Wellspring", "{2}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this artifact enters or is put into a graveyard from the battlefield, draw a card."),
    )
}
