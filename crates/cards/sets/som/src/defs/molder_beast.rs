use crate::ids::MOLDER_BEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Molder Beast: Trample
// Whenever an artifact is put into a graveyard from the battlefield, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOLDER_BEAST, "Molder Beast", "{4}{G}", &["Beast"], 5, 3)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::pump_self(2, 0),
            )
            .with_text("Whenever an artifact is put into a graveyard from the battlefield, this creature gets +2/+0 until end of turn."),
        )
}
