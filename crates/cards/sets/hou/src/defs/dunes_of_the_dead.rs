use crate::helpers::*;
use crate::ids::DUNES_OF_THE_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Dunes of the Dead: {T}: Add {C}.
// When this land is put into a graveyard from the battlefield, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(DUNES_OF_THE_DEAD, "Dunes of the Dead").with_subtypes(&["Desert"])
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Graveyard)
                    .object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::create_tokens(token("hou", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("When this land is put into a graveyard from the battlefield, create a 2/2 black Zombie creature token."),
    )
}
