use crate::helpers::*;
use crate::ids::MYCOSYNTH_WELLSPRING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mycosynth Wellspring: When this artifact enters or is put into a graveyard from the battlefield, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let search = || Effect::Optional {
        effect: Box::new(search_basic_lands(1, CardDestination::Hand)),
    };
    let text = "When this artifact enters or is put into a graveyard from the battlefield, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.";
    CardDefinition::artifact(MYCOSYNTH_WELLSPRING, "Mycosynth Wellspring", "{2}")
        .with_ability(Ability::triggered(Trigger::this_enters(), vec![], search()).with_text(text))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                search(),
            )
            .with_text(text),
        )
}
