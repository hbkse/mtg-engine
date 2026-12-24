use crate::helpers::*;
use crate::ids::TARRIANS_SOULCLEAVER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;

// Tarrian's Soulcleaver: Equipped creature has vigilance.
// Whenever another artifact or creature is put into a graveyard from the battlefield, put a +1/+1 counter on equipped creature.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TARRIANS_SOULCLEAVER, "Tarrian's Soulcleaver", "{1}", "{2}")
        .legendary()
        .with_ability(Ability::grant(
            mtg_engine_core::target::ObjectFilter::attached(),
            Keyword::Vigilance,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    artifact_or_creature().other(),
                    FilterZone::Battlefield,
                ),
                vec![],
                plus_one_counter(Objects::Attached),
            )
            .with_text("Whenever another artifact or creature is put into a graveyard from the battlefield, put a +1/+1 counter on equipped creature."),
        )
}
